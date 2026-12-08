use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::welcome;
use crate::http::handlers::signup;
use crate::http::handlers::login;
use crate::http::handlers::setup;
use crate::http::handlers::mail_verify;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/signup", signup::show);
    route.get("/login", login::show);
    route.get("/setup", setup::show);
    route.get("/mail_verify", mail_verify::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
