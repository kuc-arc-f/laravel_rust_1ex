use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render("home", props! { laravelVersion => laravel::VERSION })
}
