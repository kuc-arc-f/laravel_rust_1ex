//use anyhow::{ensure, Context, Result};
use laravel::prelude::*;
use laravel::db;

use dotenvy::dotenv;
use reqwest;
use serde_json::json;
use serde::{Deserialize, Serialize};
use std::env;

#[laravel::input]
pub struct NewPost {
    name: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct SendPost {
    table: String,
    sql: String,
}

pub async fn add(request: Request) -> laravel::Result<std::string::String> {
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

    let req: NewPost = request.parse()?;
    println!("name: {:?}", req.name);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    let client = reqwest::Client::new();
    let sql= format!(r#"INSERT INTO 
    chat 
    (name) VALUES ('{}');"# , req.name);
    println!("sql={}", sql);    
    let send_body = SendPost {
        table: "chat".to_string(),
        sql: sql.to_string(),
    };
    let api_path = format!("{api_url}/api/update");    
    println!("api_path={}", api_path);
    let res = client
        .post(&api_path)
        .json(&send_body)
        .send()
        .await?;

    let status = res.status();
    let text = res.text().await?;
    println!("Status: {}\nBody: {}", status, text);   

    return Ok(json_response.to_string());


    db::query!("INSERT INTO chats (name) VALUES ({req.name})")
        .insert()
        .await?;

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": String::new() });
    return Ok(json_response.to_string());
}

pub async fn list() -> laravel::Result<std::string::String> {
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    let sql= format!(r#"SELECT * FROM chat ORDER BY id DESC;"#);
    println!("sql={}", sql);
    let send_body = SendPost {
        table: "chat".to_string(),
        sql: sql.to_string(),
    };
    let api_path = format!("{api_url}/api/chat_list");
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
    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": text.to_string() });

    return Ok(json_response.to_string());
}
