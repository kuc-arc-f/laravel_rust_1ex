//use anyhow::{ensure, Context, Result};
use laravel::prelude::*;

use dotenvy::dotenv;
use reqwest;
use serde_json::json;
use serde::{Deserialize, Serialize};
use std::env;

#[laravel::input]
pub struct NewPost {
    project_id: i64,
}
#[laravel::input]
pub struct AddPost {
    project_id: i64,
    user_id: i64,
    title: String,
    complete: i64,
    start_date: i64,
    status: String,
}
#[laravel::input]
pub struct DeletePost {
    id: i64,
}

#[laravel::input]
pub struct UpdatePost {
    id: i64,
    project_id: i64,
    user_id: i64,
    title: String,
    complete: i64,
    start_date: i64,
    status: String,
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

    let req: AddPost = request.parse()?;
    println!("project_id={}", req.project_id);
    println!("user_id={}", req.user_id);
    println!("title={}", req.title);
    println!("complete={}", req.complete);
    println!("start_date={}", req.start_date);

    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    let client = reqwest::Client::new();
    let sql= format!(r#"INSERT INTO task_item 
    (title, content, project_id, complete, start_date, status, user_id) 
    VALUES 
    ('{}','', {} ,{} , {} 
    , '{}' ,{})"#,
    req.title,
    req.project_id,
    req.complete,
    req.start_date,
    req.status,
    req.user_id
    );
    println!("sql={}", sql);    
    let send_body = SendPost {
        table: "project".to_string(),
        sql: sql.to_string(),
    };
    let api_path = format!("{api_url}/api/update");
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

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": "".to_string() });
    return Ok(json_response.to_string());
}

pub async fn list(request: Request) -> laravel::Result<std::string::String> {
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

    let req: NewPost = request.parse()?;
    println!("project_id={}", req.project_id);

    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });

    let sql= format!(r#"SELECT *
    FROM task_item
    WHERE project_id = {} 
    ORDER BY id DESC"#, req.project_id);
    println!("sql={}", sql);
    let send_body = SendPost {
        table: "task_item".to_string(),
        sql: sql.to_string(),
    };
    let api_path = format!("{api_url}/api/task_item_list");
    println!("api_path={}", api_path);
    let client = reqwest::Client::new();    
    let res = client
        .post(&api_path)
        .json(&send_body)
        .send()
        .await?;

    let status = res.status();
    let text = res.text().await?;
    //println!("Status: {}\nBody: {}", status, text);
    println!("Status: {}\n", status);
    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": text.to_string() });
    return Ok(json_response.to_string());
}

pub async fn delete(request: Request) -> laravel::Result<std::string::String> {
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

    let req: DeletePost = request.parse()?;
    println!("id={}", req.id);

    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    let sql= format!("DELETE FROM task_item WHERE id= {}",
     req.id);
    println!("sql={}", sql);
    let send_body = SendPost {
        table: "task_item".to_string(),
        sql: sql.to_string(),
    };
    let api_path = format!("{api_url}/api/update");    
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
    if status == 201 {
        json_response = json!({ "ret": 1 , "message": "".to_string() , "data": "".to_string() });
        return Ok(json_response.to_string());
    }   
    json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    return Ok(json_response.to_string());
}

pub async fn update(request: Request) -> laravel::Result<std::string::String> {
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

    let req: UpdatePost = request.parse()?;
    println!("id={}", req.id);
    println!("project_id={}", req.project_id);
    println!("user_id={}", req.user_id);
    println!("title={}", req.title);
    println!("complete={}", req.complete);
    println!("start_date={}", req.start_date);

    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    let sql= format!(r#"UPDATE task_item 
    SET title = '{}' ,
    complete= {} ,
    start_date = {} ,
    status = '{}'
    WHERE id= {}"#,
    req.title,
    req.complete,
    req.start_date,
    req.status,
    req.id    
    );
    println!("sql={}", sql);
    let send_body = SendPost {
        table: "task_item".to_string(),
        sql: sql.to_string(),
    };
    let api_path = format!("{api_url}/api/update");    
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
    if status == 201 {
        json_response = json!({ "ret": 1 , "message": "".to_string() , "data": "".to_string() });
        return Ok(json_response.to_string());
    }  
    json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    return Ok(json_response.to_string());
}