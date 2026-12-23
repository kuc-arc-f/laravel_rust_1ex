use laravel::prelude::*;

use crate::http::handlers::welcome;
use crate::http::handlers::signup;
use crate::http::handlers::login;
use crate::http::handlers::project;
use crate::http::handlers::task_item;
use crate::http::handlers::chat_list;
use crate::http::handlers::chat;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/login", login::show);
    route.get("/chat", chat::show);
    route.get("/chat_list", chat_list::show);
    route.get("/project", project::show);
    route.get("/task_item", task_item::show);
    route.get("/signup", signup::show);

    route.fallback(async || laravel::abort(404));
}
