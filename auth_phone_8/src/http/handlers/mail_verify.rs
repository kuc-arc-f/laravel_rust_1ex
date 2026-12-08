use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render("mail_verify", props! { laravelVersion => laravel::VERSION })
}
