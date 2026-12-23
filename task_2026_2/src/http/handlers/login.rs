use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render("login", props! { laravelVersion => laravel::VERSION })
}
