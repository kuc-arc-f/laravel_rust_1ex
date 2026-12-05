use anyhow::{ensure, Context, Result};
use laravel::prelude::*;
use laravel::db;

use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{SaltString, PasswordHash, rand_core::OsRng};
use serde_json::json;
use serde::{Deserialize, Serialize};
use std::error::Error;
use totp_rs::{Algorithm, Secret, TOTP};

const ISSUER: &str = "MyWebApp"; // 認証アプリに表示されるサービス名
const COOKIE: &str = "sid";
const SESSION_TTL_SEC: i64 = 60 * 60 * 8;

#[laravel::input]
pub struct NewPost {
    user_id: i64,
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
fn build_totp(secret_b32: &str, username: &str) -> TOTP {
    let bytes = Secret::Encoded(secret_b32.to_string()).to_bytes().unwrap();
    // SHA1 / 6桁 / skew 1 (前後30秒許容) / 30秒周期 … Google Authenticator 互換
    TOTP::new(Algorithm::SHA1, 6, 1, 30, bytes, Some(ISSUER.to_string()), username.to_string())
        .unwrap()
}
pub async fn invoke(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let req: NewPost = request.parse()?;
    println!("user_id: {:?}", req.user_id);
    let user_id = &req.user_id;
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });

    let users = db::query!("SELECT id, name , totp_secret FROM users WHERE id = {user_id}")
        .select_result_sets()
        .await?;
    let mut id_num = 0;
    let mut name_str = String::new();
    let mut totp_secret_str = String::new();
    let mut count_num = 0;
    for row in &users[0].rows {
        id_num = row.try_get("id").unwrap();
        name_str = row.try_get("name").unwrap();
        totp_secret_str = row.try_get("totp_secret").unwrap();
        println!("id={}", id_num);
        println!("name_str={}", &name_str);    
        println!("totp_secret_str={}", &totp_secret_str);    
        count_num += 1;
    }
    println!("count_num={}", count_num);    

    if count_num == 0 {
        println!("error , user NONE");
        json_response = json!({ "ret": -1 , "message": "error, user NONE".to_string() ,"data": "".to_string() });
        return Ok(json_response.to_string());
    }
    let totp = build_totp(&totp_secret_str, &name_str);
    let qr_b64 = totp.get_qr_base64().unwrap(); // PNG (base64) ← qrcode クレートで生成
    println!("#qr_b64");
    println!("{:?}", &qr_b64);   

    json_response = json!({ "ret": 1 , "message": "".to_string(), "qr_b64": &qr_b64 });
    return Ok(json_response.to_string());
}
