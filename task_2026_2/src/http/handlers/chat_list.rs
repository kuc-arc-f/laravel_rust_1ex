use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render("chat_list", props! { laravelVersion => laravel::VERSION })
}
