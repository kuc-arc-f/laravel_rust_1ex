use laravel::inertia::{self, Page, props};
use laravel::db;

pub async fn show() -> String {
    //inertia::render("Welcome", props! { laravelVersion => laravel::VERSION })
    let ret = "api_test".to_string();
    let (title, content) = ("test1", "con1");

    db::query!("INSERT INTO posts (title, content) VALUES ({title}, {content})")
        .insert()
        .await.unwrap();

    //let updated = db::query!("UPDATE users SET votes = 100 WHERE name = {name}")
    //    .update()
    //    .await?;
    //let deleted = db::query!("DELETE FROM users WHERE votes < 10").delete().await?;
    let items = db::query!("SELECT * FROM posts")
        .select_result_sets()
        .await.unwrap();
    let mut title_str = String::new();
    let mut content_str = String::new();
    for row in &items[0].rows {
        title_str = row.try_get("title").unwrap();
        content_str = row.try_get("content").unwrap();
    }
    println!("title: {}, content: {}", title_str, content_str);

    return ret;
}
