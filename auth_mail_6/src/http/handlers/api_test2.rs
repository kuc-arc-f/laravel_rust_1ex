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

pub async fn test(request: Request) -> laravel::Result<std::string::String> {
    let ret = "api_test".to_string();
    let post: NewPost = request.parse()?;
    println!("title: {:?}, content: {:?}", post.title, post.content);

    let (title, content) = ("test1", "con1");
    db::query!("INSERT INTO posts (title, content) VALUES ({post.title}, {post.content})")
        .insert()
        .await?;
    let items = db::query!("SELECT * FROM posts ORDER BY id DESC LIMIT 100")
        .select_result_sets()
        .await?;
    let mut id_num = 0;
    let mut title_str = String::new();
    let mut content_str = String::new();
    let mut itemsPosts: Vec<ResPost> = Vec::new();
    for row in &items[0].rows {
        id_num = row.try_get("id").unwrap();
        title_str = row.try_get("title").unwrap();
        content_str = row.try_get("content").unwrap();
        println!("id={} , title: {}, content: {}", id_num, title_str, content_str);
        let postRow = ResPost {
            id: id_num,
            title: title_str,
            content: content_str,
        };
        itemsPosts.push(postRow);
    }

    //let resp = ResPost {
    //    title: "test1".to_string(),
    //    content: "con1".to_string(),
    //};
    let json = serde_json::to_string(&itemsPosts)?;
    let json_response = json!({ "data": &json });
    return Ok(json_response.to_string());
}
