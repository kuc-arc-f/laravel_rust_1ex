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
    body: String,
}
#[laravel::input]
pub struct ListPost {
    chat_id: i64,
}
#[laravel::input]
pub struct DeletePost {
    id: i64,
}
#[laravel::input]
pub struct UpdatePost {
    id: i64,
    body: String,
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
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    let client = reqwest::Client::new();
    let sql= format!(r#"INSERT INTO chat_post 
     (chat_id, user_id , body) 
     VALUES ({}, {} , '{}');"# ,
      req.chat_id,
      req.user_id,
      req.body
    );
    println!("sql={}", sql);   
    let send_body = SendPost {
        table: "chat_post".to_string(),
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

pub async fn delete(request: Request) -> laravel::Result<std::string::String> {
   println!("#delete-start");
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

    let req: DeletePost = request.parse()?;
    println!("id: {:?}", req.id);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });

    let client = reqwest::Client::new();
    let sql= format!(r#"DELETE FROM chat_post  
    WHERE id={};"# , req.id);
    println!("sql={}", sql);    
    let send_body = SendPost {
        table: "chat_post".to_string(),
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

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": String::new() });
    return Ok(json_response.to_string());
}

pub async fn list(request: Request) -> laravel::Result<std::string::String> {
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");
    let req: ListPost = request.parse()?;
    println!("chat_id: {:?}", req.chat_id);    

    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct ListSend {
        pub chat_id: i64,
    }    
    let send_body = ListSend {
        chat_id: req.chat_id,
    };
    let api_path = format!("{api_url}/api/chat_post_list");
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

pub async fn update(request: Request) -> laravel::Result<std::string::String> {
    let req: UpdatePost = request.parse()?;
    println!("id: {:?}", req.id);
    println!("body: {:?}", req.body);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    
    db::query!(r#"UPDATE chat_post 
    SET body={req.body} WHERE id = {req.id}"#)
        .update()
        .await?;

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": String::new() });
    return Ok(json_response.to_string());
}