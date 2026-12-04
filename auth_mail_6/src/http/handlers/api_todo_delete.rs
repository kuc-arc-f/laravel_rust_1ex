use laravel::prelude::*;
use laravel::db;
use serde_json::json;
use serde::{Deserialize, Serialize};

#[laravel::input]
pub struct NewPost {
    title: String,
    content: String,
}
#[laravel::input]
pub struct DeleteReq {
    id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
struct ResPost {
    id: i64,
}

pub async fn delete(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let post: DeleteReq = request.parse()?;
    println!("id: {}", post.id);
    db::query!("DELETE FROM todos WHERE id={post.id}")
        .delete()
        .await?;
    let resp = ResPost {
        id: post.id
    };
    let json = serde_json::to_string(&resp)?;
    let json_response = json!({ "data": &json });
    return Ok(json_response.to_string());
}
