use laravel::prelude::*;
use serde_json::json;
//use crate::http::handlers::api_test;
//use crate::http::handlers::api_test2;
//use crate::http::handlers::api_test3;
use crate::http::handlers::api_todo_add;
use crate::http::handlers::api_todo_delete;
use crate::http::handlers::api_todo_select;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    //route.get("/api_test", async || Json(json!({ "test": api_test::show().await })));
    //route.post("/api_test2", api_test2::test);
    //route.post("/api_test3", api_test3::delete);
    route.post("/api_todo_add", api_todo_add::add);
    route.post("/api_todo_delete", api_todo_delete::delete);
    route.post("/api_todo_select", api_todo_select::select);
}
