use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render("about", props! { laravelVersion => laravel::VERSION })
}
