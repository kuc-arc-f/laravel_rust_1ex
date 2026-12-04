use anyhow::{ensure, Context, Result};
use laravel::prelude::*;
use laravel::db;

use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{SaltString, PasswordHash, rand_core::OsRng};
use rand::{Rng, RngCore};
use serde_json::json;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::error::Error;
use std::{env, str::FromStr, sync::Arc, time::{SystemTime, UNIX_EPOCH}};

const OTP_TTL_SECS: i64 = 10 * 60; // OTP 有効期限 10 分
const OTP_RESEND_INTERVAL: i64 = 60; // 再送間隔 60 秒
const OTP_MAX_ATTEMPTS: i64 = 5; // 試行上限
const SESSION_TTL_SECS: i64 = 7 * 24 * 3600; // セッション 7 日
const SESSION_COOKIE: &str = "session";

#[laravel::input]
pub struct NewPost {
    email: String,
    code: String,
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
fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64
}
fn sha256_hex(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}
//fn otp_hash_hex(pepper: $str, user_id: i64, code: &str) -> String {
//    sha256_hex(&format!("{}:{}:{}", pepper, user_id, code))
//}

pub async fn invoke(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    dotenvy::dotenv().ok();
    let pepper = env::var("OTP_PEPPER")
        .expect("OTP_PEPPER が設定されていません");

    let req: NewPost = request.parse()?;
    println!("email: {:?}, code: {:?}", req.email, req.code);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });

    let email = normalize_email(&req.email);
    if !valid_email(&email) {
        println!("メールアドレスが不正です");
        json_response = json!({ "ret": -1 , "data": "メールアドレスが不正です".to_string() });
        return Ok(json_response.to_string());
    }    
    let users = db::query!("SELECT id, password_hash FROM users WHERE email = {email}")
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
    if count_num == 0 {
        println!("error , user NONE");
        json_response = json!({ "ret": -1 , "message": "error, user NONE".to_string() ,"data": "".to_string() });
        return Ok(json_response.to_string());
    }
    let opts = db::query!(r#"SELECT id , created_at, code_hash , expires_at , attempts 
    FROM otps 
    WHERE user_id={id_num} ORDER BY id DESC LIMIT 1"#)
        .select_result_sets()
        .await?;
    let mut opt_id_num = 0;
    let mut opt_create = 0;
    let mut opt_count_num = 0;
    let mut opt_expires_at = 0;
    let mut opt_attempts = 0;
    let mut code_hash_str = "".to_string();
    for row in &opts[0].rows {
        opt_id_num = row.try_get("id").unwrap();
        code_hash_str = row.try_get("code_hash").unwrap();
        opt_create = row.try_get("created_at").unwrap();
        opt_expires_at = row.try_get("expires_at").unwrap();
        opt_attempts = row.try_get("attempts").unwrap();
        println!("opt_id_num={}", opt_id_num);
        println!("opt_create={}", opt_create);
        println!("opt_expires_at={}", opt_expires_at);
        println!("opt_attempts={}", opt_attempts);


        opt_count_num += 1;
    }
    println!("code_hash_str={}", code_hash_str);
    if opt_count_num == 0 {
        json_response = json!({ "ret": -1 , "message": "error, opts data NONE".to_string() ,"data": "".to_string() });
        return Ok(json_response.to_string());
    }
    if opt_expires_at < now() || opt_attempts >= OTP_MAX_ATTEMPTS {
        db::query!("DELETE FROM otps WHERE id={opt_id_num}")
            .delete()
            .await.unwrap();
        json_response = json!({ "ret": -1 , "message": "error, opts data=NG".to_string() ,"data": "".to_string() });
        return Ok(json_response.to_string());
    }  
    //let ok: bool = otp_hash(&s, uid, req.code.trim()).as_bytes().ct_eq(code_hash.as_bytes()).into();
    if code_hash_str !=  req.code.trim() {
        json_response = json!({ "ret": -1 , "message": "error, code=NG".to_string() ,"data": "".to_string() });
        return Ok(json_response.to_string());
    }
    db::query!("UPDATE users SET email_verified = 1 WHERE id = {id_num}")
    .update()
    .await.unwrap();
    db::query!("DELETE FROM otps WHERE user_id={id_num}")
        .delete()
        .await.unwrap();   

    let mut itemsPosts: Vec<ResPost> = Vec::new();    
    let json = serde_json::to_string(&itemsPosts)?;
    json_response = json!({ "ret": 1 , "message": "".to_string() });
    return Ok(json_response.to_string());
}
