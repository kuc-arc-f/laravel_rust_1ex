use anyhow::{ensure, Context, Result};
use laravel::prelude::*;
use laravel::db;

use argon2::{Argon2, PasswordHasher};
use argon2::password_hash::{SaltString, PasswordHash, rand_core::OsRng};
use serde_json::json;
use serde::{Deserialize, Serialize};
use std::error::Error;
use totp_rs::{Algorithm, Secret, TOTP};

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
pub async fn register(request: Request) -> laravel::Result<std::string::String> {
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
    let users = db::query!("SELECT id, email_verified FROM users WHERE email = {email}")
        .select_result_sets()
        .await?;
    let mut id_num = 0;
    let mut count_num = 0;
    for row in &users[0].rows {
        id_num = row.try_get("id").unwrap();
        println!("id={}", id_num);
        count_num += 1;
    }
    println!("count_num={}", count_num);    
    if count_num > 0 {
        println!("メールアドレスはすでに登録されています");
        json_response = json!({ "ret": -1 , "message": "メールアドレスはすでに登録されています".to_string() ,"data": "".to_string() });
        return Ok(json_response.to_string());
    }
    // get-hash
    let secret = Secret::generate_secret().to_encoded().to_string(); // base32
    let phc = hash_password(&password).expect("error , hash_password");
    println!("phc: {}", phc);
    db::query!(r#"INSERT INTO users (name , email, password_hash, totp_secret)
      VALUES 
      ({email}, {email} , {phc} , {secret})"#)
        .insert()
        .await?;
    let mut itemsPosts: Vec<ResPost> = Vec::new();
    
    let json = serde_json::to_string(&itemsPosts)?;
    json_response = json!({ "data": &json });
    return Ok(json_response.to_string());
}
