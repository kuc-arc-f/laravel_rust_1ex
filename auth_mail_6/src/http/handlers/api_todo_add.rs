use laravel::prelude::*;
use laravel::db;
use serde_json::json;
use serde::{Deserialize, Serialize};

#[laravel::input]
pub struct NewPost {
    title: String,
    content: String,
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
    println!("title: {:?}, content: {:?}", todo.title, todo.content);

    let (title, content) = ("test1", "con1");
    db::query!("INSERT INTO todos (title, content) VALUES ({todo.title}, {todo.content})")
        .insert()
        .await?;
    let resp = ResPost {
        id: 0,
        title: todo.title.to_string(),
        content: todo.content.to_string(),
    };
    let json = serde_json::to_string(&resp)?;
    let json_response = json!({ "data": &json });
    return Ok(json_response.to_string());
}
