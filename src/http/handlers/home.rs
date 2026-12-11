use laravel::inertia::{self, Page, props};

pub async fn index() -> Page {
    inertia::render("Index", props! { laravelVersion => laravel::VERSION })
}
