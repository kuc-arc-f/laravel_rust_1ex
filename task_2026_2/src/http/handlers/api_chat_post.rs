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
/*
    db::query!(r#"DELETE FROM chat_post 
    WHERE id = {req.chat_post_id}
    "#)
        .delete()
        .await?;
*/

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



    let items = db::query!(r#"SELECT chat_post.id
  , chat_post.chat_id
  ,chat_post.user_id
  ,chat_post.title
  ,chat_post.body
  ,TO_CHAR(chat_post.created_at, 'YYYY-MM-DD HH24:MI') AS created_date
  ,users.name
  FROM chat_post
  LEFT OUTER JOIN users ON
  (users.id = chat_post.user_id)
  WHERE chat_post.chat_id = {req.chat_id}
  ORDER BY chat_post.id DESC   
  LIMIT 1000    
    "#)
        .select_result_sets()
        .await?;
    #[derive(Debug, Serialize, Deserialize)]
    struct OutPost {
        id: i64,
        chat_id: i64,
        user_id: i64,
        name: String,
        body: String,
        created_date: String,
    }    
    let mut id_num: i64;
    let mut chat_id: i64;
    let mut user_id: i64;
    let mut name_str: String;
    let mut created_date: String;
    let mut body: String;
    let mut items_posts: Vec<OutPost> = Vec::new();
    for row in &items[0].rows {
        id_num = row.try_get("id").unwrap();
        chat_id = row.try_get("chat_id").unwrap();
        user_id = row.try_get("user_id").unwrap();
        body = row.try_get("body").unwrap();
        name_str = row.try_get("name").unwrap();
        created_date = row.try_get("created_date").unwrap();
        println!("id={}", id_num);
        let post_row = OutPost {
            id: id_num,
            chat_id: chat_id,
            user_id: user_id,
            name: name_str.to_string(),
            body: body.to_string(),
            created_date: created_date.to_string(),
        };
        items_posts.push(post_row);
    }
    let out_data = serde_json::to_string(&items_posts)?;
    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": out_data.to_string() });
    return Ok(json_response.to_string());
}

pub async fn update(request: Request) -> laravel::Result<std::string::String> {
    //let ret = "api_test".to_string();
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