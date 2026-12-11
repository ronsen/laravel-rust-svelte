use laravel::inertia::{self, Page, props};

use crate::models::Post;

#[laravel::input(fills = Post)]
#[validate(anyone)]
pub struct StorePost {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

#[laravel::input(fills = Post)]
#[validate(anyone)]
pub struct UpdatePost {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render("posts/Create", props! {}))
}

pub async fn show(post: Post) -> laravel::Result<Page> {
    Ok(inertia::render("posts/Show", props! {post}))
}
