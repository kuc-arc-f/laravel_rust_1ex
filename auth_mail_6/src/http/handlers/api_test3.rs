use laravel::prelude::*;
use laravel::db;
use serde_json::json;
use serde::{Deserialize, Serialize};

#[laravel::input]
pub struct DeleteReq {
    id: i64,
}
#[derive(Debug, Serialize, Deserialize)]
struct ResPost {
    title: String,
    content: String,
}

pub async fn delete(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let post: DeleteReq = request.parse()?;
    //println!("title: {:?}, content: {:?}", post.title, post.content);
    println!("id: {}", post.id);
    db::query!("DELETE FROM posts WHERE id={post.id}")
        .delete()
        .await?;
//    //let deleted = db::query!("DELETE FROM users WHERE votes < 10").delete().await?;
    
/*
    let (title, content) = ("test1", "con1");
    db::query!("INSERT INTO posts (title, content) VALUES ({post.title}, {post.content})")
        .insert()
        .await?;
    let items = db::query!("SELECT * FROM posts")
        .select_result_sets()
        .await?;
    let mut title_str = String::new();
    let mut content_str = String::new();
    let mut itemsPosts: Vec<ResPost> = Vec::new();
    for row in &items[0].rows {
        title_str = row.try_get("title").unwrap();
        content_str = row.try_get("content").unwrap();
        println!("title: {}, content: {}", title_str, content_str);
        let postRow = ResPost {
            title: "test1".to_string(),
            content: "con1".to_string(),
        };
        itemsPosts.push(postRow);
    }
        */
    //let resp = ResPost {
    //    title: "test1".to_string(),
    //    content: "con1".to_string(),
    //};
    //let json = serde_json::to_string(&itemsPosts)?;
    //let json_response = json!({ "data": &json });
    return Ok("".to_string());
}
