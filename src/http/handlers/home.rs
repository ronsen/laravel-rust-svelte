use laravel::inertia::{self, Page, props};

use crate::models::Post;

pub async fn index() -> laravel::Result<Page> {
    let posts = Post::query()
        .order_by(Post::created_at.desc())
        .order_by(Post::id.desc())
        .simple_paginate(10)
        .await?;

    Ok(inertia::render(
        "Index",
        props! { posts, laravelVersion => laravel::VERSION },
    ))
}
