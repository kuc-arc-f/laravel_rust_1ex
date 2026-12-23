use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::api_chat;
use crate::http::handlers::api_chat_post;
use crate::http::handlers::api_chat_thread;
use crate::http::handlers::api_user_register;
use crate::http::handlers::api_user_login;
use crate::http::handlers::api_task_item;
use crate::http::handlers::api_project_add;
use crate::http::handlers::api_project_list;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/chat_add", api_chat::add);
    route.post("/chat_list", api_chat::list);
    route.post("/chat_post_add", api_chat_post::add);
    route.post("/chat_post_list", api_chat_post::list);
    route.post("/chat_post_delete", api_chat_post::delete);
    route.post("/chat_post_update", api_chat_post::update);
    route.post("/chat_thread_add", api_chat_thread::add);
    route.post("/chat_thread_list", api_chat_thread::list);
    route.post("/chat_thread_delete", api_chat_thread::delete);
    route.post("/user_register", api_user_register::register);
    route.post("/user_login", api_user_login::invoke);
    route.post("/task_item_list", api_task_item::list);
    route.post("/task_item_add", api_task_item::add);
    route.post("/task_item_update", api_task_item::update);
    route.post("/task_item_delete", api_task_item::delete);
    route.post("/project_add", api_project_add::invoke);
    route.post("/project_list", api_project_list::invoke);
}
