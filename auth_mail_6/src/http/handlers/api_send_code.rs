use anyhow::{ensure, Context, Result};
use laravel::prelude::*;
use laravel::db;
use lettre::{
    transport::smtp::authentication::Credentials, AsyncSmtpTransport, AsyncTransport, Message,
    Tokio1Executor,
    SmtpTransport,
    Transport,
    message::{Mailbox, SinglePart, header::ContentType},
};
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

// ---------- OTP 送信 ----------
async fn send_otp(
    user_id: i64, email_str: &str
) -> std::result::Result<(), Box<dyn std::error::Error>> 
{
    dotenvy::dotenv().ok();
    let pepper = env::var("OTP_PEPPER")
        .expect("OTP_PEPPER が設定されていません");

    let send_to = &email_str;
    let username = env::var("SMTP_USER")
        .expect("SMTP_USER が設定されていません");

    let app_password = env::var("SMTP_PASS")
        .expect("SMTP_PASS が設定されていません");
    let code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));
    println!("code={}", &code);
    //let otp_hash = sha256_hex(&format!("{}:{}:{}", pepper, user_id, code));
    db::query!("DELETE FROM otps WHERE user_id={user_id}")
        .delete()
        .await.unwrap();

    let no_plus_val = now()+ OTP_TTL_SECS;
    let no_val = now();
    db::query!(r#"INSERT INTO otps 
        (user_id, code_hash, expires_at, attempts, created_at) VALUES
        ({user_id}, {code}, {no_plus_val}, 0, {no_val})
        "#)
        .insert()
        .await.unwrap();

    //send_mail
    let body_str = format!(
        "確認コード: {code}\n\n有効期限は {} 分です。心当たりがない場合は無視してください。", 
        OTP_TTL_SECS / 60);    
    let email = Message::builder()
        .from(Mailbox::new(None, username.parse()?))
        .to(Mailbox::new(None, send_to.parse()?))
        .subject("Your verification code")
        .singlepart(
            SinglePart::builder()
                .header(ContentType::TEXT_PLAIN)
                .body(body_str.to_string())
        )?;
    let creds = Credentials::new(username.to_string(), app_password.to_string());
    let mailer = SmtpTransport::starttls_relay("smtp.gmail.com")?
        .credentials(creds)
        .build();

    mailer.send(&email)?;
    Ok(())
}


pub async fn invoke(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let req: NewPost = request.parse()?;
    //println!("email: {:?}, password: {:?}", req.email, req.password);
    println!("email: {:?}" , req.email);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });

    let email = normalize_email(&req.email);
    if !valid_email(&email) {
        println!("メールアドレスが不正です");
        json_response = json!({ "ret": -1 , "data": "メールアドレスが不正です".to_string() });
        return Ok(json_response.to_string());
    }
    let users = db::query!("SELECT id, password_hash, email_verified FROM users WHERE email = {email}")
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
    // 再送レート制限
    let opts = db::query!("SELECT created_at FROM otps WHERE user_id={id_num} ORDER BY id DESC LIMIT 1")
        .select_result_sets()
        .await?;
    let mut opt_create = 0;
    let mut opt_count_num = 0;
    for row in &opts[0].rows {
        opt_create = row.try_get("created_at").unwrap();
        println!("opt_create={}", opt_create);
        opt_count_num += 1;
    }
    if opt_count_num > 0 {
        if now() - opt_create < OTP_RESEND_INTERVAL {
            println!("error , too many request");
            json_response = json!({ "ret": -1 , "message": "しばらく待ってから再送してください".to_string() ,"data": "".to_string() });
            return Ok(json_response.to_string());
        }
    }

    send_otp(id_num, &email).await.unwrap();
    let mut itemsPosts: Vec<ResPost> = Vec::new();    
    let json = serde_json::to_string(&itemsPosts)?;
    json_response = json!({ "ret": 1 , "message": "".to_string() });
    return Ok(json_response.to_string());
}
