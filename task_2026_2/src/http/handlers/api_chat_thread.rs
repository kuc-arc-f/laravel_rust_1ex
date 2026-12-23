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
    chat_id: i64,
    user_id: i64,
    chat_post_id: i64,
    body: String,
}
#[laravel::input]
pub struct ListPost {
    chat_post_id: i64,
}
#[laravel::input]
pub struct DeletePost {
    id: i64,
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
    println!("body: {:?}", req.body);
    println!("chat_post_id: {:?}", req.chat_post_id);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });

    let client = reqwest::Client::new();
    let sql= format!(r#"INSERT INTO thread 
     (chat_id, user_id , chat_post_id, body ) 
     VALUES 
     ({}, {}, {} , '{}')"#
      , req.chat_id
      , req.user_id
      , req.chat_post_id
      , req.body);
    println!("sql={}", sql);    
    let send_body = SendPost {
        table: "thread".to_string(),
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


    db::query!(r#"INSERT INTO threads 
     (chat_id, user_id , chat_post_id, body , created_at) 
     VALUES ({req.chat_id}, {req.user_id}, {req.chat_post_id} ,{req.body}, NOW())"#)
        .insert()
        .await?;

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": String::new() });
    return Ok(json_response.to_string());
}

pub async fn delete(request: Request) -> laravel::Result<std::string::String> {
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

    let req: DeletePost = request.parse()?;
    println!("id={:?}", req.id);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    return Ok(json_response.to_string());

    let client = reqwest::Client::new();
    let sql= format!(r#"DELETE FROM thread  
    WHERE id={})"# , req.id);
    println!("sql={}", sql);    
    let send_body = SendPost {
        table: "thread".to_string(),
        sql: sql.to_string(),
    };
    let api_path = format!("{api_url}/api/update");    
    println!("api_path={}", api_path);
    return Ok(json_response.to_string());

    db::query!(r#"DELETE FROM threads 
    WHERE
    id = {req.id}"#)
        .delete()
        .await?;

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": String::new() });
    return Ok(json_response.to_string());
}
pub async fn list(request: Request) -> laravel::Result<std::string::String> {
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

    let req: ListPost = request.parse()?;
    println!("chat_post_id: {:?}", req.chat_post_id);    
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct ListSend {
        pub chat_post_id: i64,
    }    
    let send_body = ListSend {
        chat_post_id: req.chat_post_id,
    };
    let api_path = format!("{api_url}/api/chat_thread_list");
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

    let mut json_response = json!({ "ret": 1, "message": "".to_string() , "data": text.to_string() });

    return Ok(json_response.to_string());
}
