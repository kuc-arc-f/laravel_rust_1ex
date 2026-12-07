use laravel::prelude::*;
use serde_json::json;
use crate::http::handlers::api_todo_add;
use crate::http::handlers::api_todo_delete;
use crate::http::handlers::api_todo_select;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/api_todo_add", api_todo_add::add);
    route.post("/api_todo_delete", api_todo_delete::delete);
    route.post("/api_todo_select", api_todo_select::select);
    
    route.fallback(async || laravel::abort(404));
}
