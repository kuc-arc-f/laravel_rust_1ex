use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::api_user_register;
use crate::http::handlers::api_user_login;
use crate::http::handlers::api_verify_email;
use crate::http::handlers::api_verify_finish;
use crate::http::handlers::api_send_code;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/user_register", api_user_register::register);
    route.post("/user_login", api_user_login::invoke);
    route.post("/send_code", api_send_code::invoke);
    route.post("/verify_email", api_verify_email::invoke);
    route.post("/verify_finish", api_verify_finish::invoke);

    route.fallback(async || laravel::abort(404));
}
