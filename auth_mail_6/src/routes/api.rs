use laravel::prelude::*;
use serde_json::json;
use crate::http::handlers::api_todo_add;
use crate::http::handlers::api_todo_delete;
use crate::http::handlers::api_todo_select;
use crate::http::handlers::api_user_register;
use crate::http::handlers::api_user_login;
use crate::http::handlers::api_verify_email;
use crate::http::handlers::api_send_code;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/api_todo_add", api_todo_add::add);
    route.post("/api_todo_delete", api_todo_delete::delete);
    route.post("/api_todo_select", api_todo_select::select);
    route.post("/user_register", api_user_register::register);
    route.post("/user_login", api_user_login::invoke);
    route.post("/send_code", api_send_code::invoke);
    route.post("/verify_email", api_verify_email::invoke);
}
