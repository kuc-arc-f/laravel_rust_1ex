use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render("task_item", props! { laravelVersion => laravel::VERSION })
}
