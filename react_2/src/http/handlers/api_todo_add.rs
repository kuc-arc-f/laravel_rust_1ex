use laravel::prelude::*;
use laravel::db;
use serde_json::json;
use serde::{Deserialize, Serialize};

#[laravel::input]
pub struct NewPost {
    title: String,
    content: Option<String>,
}
#[derive(Debug, Serialize, Deserialize)]
struct ResPost {
    id: i64,
    title: String,
    content: String,
}

pub async fn add(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let todo: NewPost = request.parse()?;
    println!("title: {:?}", todo.title);
    
    let mut content_str = String::new();
    if let Some(s) = todo.content {
        content_str = s;
        println!("content_str={}", content_str);
    } else {
        println!("It is none");
    }
    db::query!("INSERT INTO todos (title, content) VALUES ({todo.title}, {content_str})")
        .insert()
        .await?;
    let resp = ResPost {
        id: 0,
        title: todo.title.to_string(),
        content: content_str.to_string(),
    };
    let json = serde_json::to_string(&resp)?;
    let json_response = json!({ "data": &json });
    return Ok(json_response.to_string());
}
