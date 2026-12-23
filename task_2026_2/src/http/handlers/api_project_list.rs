use dotenvy::dotenv;
use reqwest;
use serde_json::json;
use serde::{Deserialize, Serialize};
use std::env;

#[laravel::input]
pub struct NewPost {
    sql: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct ResPost {
    id: i64,
    name: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct SendPost {
    table: String,
    sql: String,
}

pub async fn invoke() -> laravel::Result<std::string::String> {
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");
    let sql= format!(r#"SELECT * FROM project ORDER BY id DESC;"#);
    println!("sql={}", sql);
    let send_body = SendPost {
        table: "project".to_string(),
        sql: sql.to_string(),
    };
    let api_path = format!("{api_url}/api/project_list");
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
        json_response = json!({ "ret": 1 , "message": "".to_string() , "data": text.to_string() });
        return Ok(json_response.to_string());
    }
    json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    return Ok(json_response.to_string());
}
