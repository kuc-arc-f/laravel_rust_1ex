//use anyhow::{ensure, Context, Result};
use laravel::prelude::*;

use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{SaltString, PasswordHash, rand_core::OsRng};
use dotenvy::dotenv;
use reqwest;
use serde_json::json;
use serde::{Deserialize, Serialize};
use std::env;

#[laravel::input]
pub struct NewPost {
    email: String,
    password: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct SendPost {
    email: String,
    password: String,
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
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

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
    let sql= format!(r#"SELECT id, password_hash, email_verified
     FROM user 
     WHERE email = {email}"#);
    println!("sql={}", sql);
    let send_body = SendPost {
        email: req.email,
        password: password.clone(),
    };
    let api_path = format!("{api_url}/api/user_login");
    println!("api_path={}", api_path);

    let client = reqwest::Client::new();    
    let res = client
        .post(&api_path)
        .json(&send_body)
        .send()
        .await?;

    let status = res.status();
    let text = res.text().await?;
    println!("Status: {}\nBody: {}", status, text);
    #[derive(Debug, Serialize, Deserialize)]
    struct ResUser {
        id: i64,
        email: String,
        password: String,
    }
    if status != 200 {
        json_response = json!({ "ret": -1 , "message": "error, user NONE".to_string() ,"data": "".to_string() });
        return Ok(json_response.to_string());
    }
    let user_row: ResUser = serde_json::from_str(&text)?;
    println!("user_row: {:?}", user_row);
    println!("user_row.id: {:?}", user_row.id);
    println!("user_row.email: {}", &user_row.email);
    println!("user_row.password: {}", &user_row.password);
    let mut id_num = 0;
    let mut count_num = 0;
    let mut password_hash_str = String::new();

    let ok = verify_password(&password, &user_row.password).expect("error , veryfy password");
    println!("password ok? {}", ok);    
    if ok == false {
        json_response = json!({ "ret": -1 , "message": "error, email or password= NG".to_string() ,"data": "".to_string() });
        return Ok(json_response.to_string());
    }
    json_response = json!({ "ret": 1 , "message": "".to_string() ,"id": user_row.id });
    return Ok(json_response.to_string());
}
