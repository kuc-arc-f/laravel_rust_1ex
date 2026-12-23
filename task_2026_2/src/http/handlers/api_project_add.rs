//use anyhow::{ensure, Context, Result};
use laravel::prelude::*;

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

pub async fn invoke(request: Request) -> laravel::Result<std::string::String> {
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");
            
    let req: NewPost = request.parse()?;
    println!("name: {:?}", req.name);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    let client = reqwest::Client::new();
    let sql= format!(r#"INSERT INTO 
    project 
    (name) VALUES ('{}')"# , req.name);
    println!("sql={}", sql);    
    let send_body = SendPost {
        table: "project".to_string(),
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

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": String::new() });
    return Ok(json_response.to_string());
}
