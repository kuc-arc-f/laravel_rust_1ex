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
    user_id: i64,
}
#[derive(Debug, Serialize, Deserialize)]
struct ResPost {
    id: i64,
    title: String,
    content: String,
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64
}
fn sha256_hex(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}

pub async fn invoke(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    dotenvy::dotenv().ok();
    let pepper = env::var("OTP_PEPPER")
        .expect("OTP_PEPPER が設定されていません");

    let req: NewPost = request.parse()?;
    let user_id = &req.user_id;
    println!("user_id: {:?}", user_id);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });

    println!("user_id={}", user_id);
    db::query!("DELETE FROM otps WHERE user_id={user_id}")
        .delete()
        .await?;  

    json_response = json!({ "ret": 1 , "message": "".to_string() });
    return Ok(json_response.to_string());
}
