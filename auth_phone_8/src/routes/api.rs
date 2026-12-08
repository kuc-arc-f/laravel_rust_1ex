use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::api_user_register;
use crate::http::handlers::api_user_login;
use crate::http::handlers::api_user_setup_start;
use crate::http::handlers::api_user_setup_finish;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/user_register", api_user_register::register);
    route.post("/user_login", api_user_login::invoke);
    route.post("/user_setup_start", api_user_setup_start::invoke);
    route.post("/user_setup_finish", api_user_setup_finish::invoke);

    route.fallback(async || laravel::abort(404));
}
