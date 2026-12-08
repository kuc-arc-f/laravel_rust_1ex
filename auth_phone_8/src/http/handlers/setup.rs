use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render("setup", props! { laravelVersion => laravel::VERSION })
}
