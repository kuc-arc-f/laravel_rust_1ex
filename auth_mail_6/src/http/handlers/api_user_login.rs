use anyhow::{ensure, Context, Result};
use laravel::prelude::*;
use laravel::db;

use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{SaltString, PasswordHash, rand_core::OsRng};
use serde_json::json;
use serde::{Deserialize, Serialize};
use std::error::Error;

#[laravel::input]
pub struct NewPost {
    email: String,
    password: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct ResPost {
    id: i64,
    title: String,
    content: String,
}

/// 入力パスワードが保存されたハッシュ（PHC 文字列）と一致するか検証
pub fn verify_password(password: &str, stored_phc: &str) -> anyhow::Result<bool, String> 
{
    let argon2 = Argon2::default();
    let parsed_hash = PasswordHash::new(stored_phc).expect("error , PasswordHash::new2);");
    match argon2.verify_password(password.as_bytes(), &parsed_hash) {
        Ok(()) => Ok(true),
        Err(argon2::password_hash::Error::Password) => Ok(false), // パスワード不一致
        Err(e) => Err("error, argon2.verify_password".to_string()), // その他エラー
    }
}
/// パスワードをハッシュ化して PHC 文字列を返す（DB にこの文字列を保存）
pub fn hash_password(password: &str) -> anyhow::Result<String, String> {
    let argon2 = Argon2::default();

    // ランダムソルト生成
    let salt = SaltString::generate(&mut OsRng);

    // ハッシュを生成して PHC 形式の文字列にする（例: $argon2id$v=19$m=4096,t=3,p=1$...）
    let password_hash = argon2.hash_password(password.as_bytes(), &salt)
    .expect("error , hash_password");

    Ok(password_hash.to_string())
}
fn normalize_email(e: &str) -> String {
    e.trim().to_lowercase()
}
fn valid_email(e: &str) -> bool {
    e.len() <= 254 && e.contains('@') && !e.starts_with('@') && !e.ends_with('@') && !e.contains(' ')
}
pub async fn invoke(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let req: NewPost = request.parse()?;
    println!("email: {:?}, password: {:?}", req.email, req.password);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });

    let email = normalize_email(&req.email);
    let password = req.password.clone();
    if !valid_email(&email) {
        println!("メールアドレスが不正です");
        json_response = json!({ "ret": -1 , "data": "メールアドレスが不正です".to_string() });
        return Ok(json_response.to_string());
    }
    if req.password.len() < 8 || req.password.len() > 128 {
        println!("パスワードは 8〜128 文字にしてください");
        json_response = json!({ "ret": -1 , "message": "パスワードは 8〜128 文字にしてください".to_string() ,"data": "".to_string() });
        return Ok(json_response.to_string());
    }

    let users = db::query!("SELECT id, password_hash, email_verified FROM users WHERE email = {email}")
        .select_result_sets()
        .await?;
    let mut id_num = 0;
    let mut count_num = 0;
    let mut password_hash_str = String::new();
    for row in &users[0].rows {
        id_num = row.try_get("id").unwrap();
        password_hash_str = row.try_get("password_hash").unwrap();
        println!("id={}", id_num);
        count_num += 1;
    }
    println!("count_num={}", count_num);    
    if count_num == 0 {
        println!("error , user NONE");
        json_response = json!({ "ret": -1 , "message": "error, user NONE".to_string() ,"data": "".to_string() });
        return Ok(json_response.to_string());
    }
    // get-hash
    //let phc = hash_password(&password_hash_str).expect("error , hash_password");
    //println!("phc: {}", phc);
    println!("password_hash_str={}", &password_hash_str);
    let ok = verify_password(&password, &password_hash_str).expect("error , veryfy password");
    println!("password ok? {}", ok);    
    if ok == false {
        json_response = json!({ "ret": -1 , "message": "error, email or password= NG".to_string() ,"data": "".to_string() });
        return Ok(json_response.to_string());
    }
    let mut itemsPosts: Vec<ResPost> = Vec::new();    
    let json = serde_json::to_string(&itemsPosts)?;
    json_response = json!({ "ret": 1 , "message": "".to_string() ,"id": id_num });
    return Ok(json_response.to_string());
}
