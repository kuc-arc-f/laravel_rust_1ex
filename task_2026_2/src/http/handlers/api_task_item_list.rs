use anyhow::{ensure, Context, Result};
use laravel::prelude::*;
use laravel::db;

use serde_json::json;
use serde::{Deserialize, Serialize};
use std::error::Error;

#[laravel::input]
pub struct NewPost {
    sql: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct ResPost {
    id: i64,
    name: String,
}
fn normalize_email(e: &str) -> String {
    e.trim().to_lowercase()
}
fn valid_email(e: &str) -> bool {
    e.len() <= 254 && e.contains('@') && !e.starts_with('@') && !e.ends_with('@') && !e.contains(' ')
}
pub async fn invoke(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    // let items = db::query!("SELECT * FROM todos ORDER BY id DESC LIMIT 100")
    let items = db::query!("SELECT id, name FROM projects ORDER BY id DESC LIMIT 100")
        .select_result_sets()
        .await?;
    let mut id_num = 0;
    let mut name_str = String::new();
    let mut content_str = String::new();
    let mut items_posts: Vec<ResPost> = Vec::new();
    for row in &items[0].rows {
        id_num = row.try_get("id").unwrap();
        name_str = row.try_get("name").unwrap();
        //println!("id={} , title: {}, content: {}", id_num, title_str, content_str);
        let postRow = ResPost {
            id: id_num,
            name: name_str,
        };
        items_posts.push(postRow);
    }
    let out_data = serde_json::to_string(&items_posts)?;
    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": out_data.to_string() });
    return Ok(json_response.to_string());
}
