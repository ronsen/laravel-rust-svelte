use laravel::db::seeder;

use crate::models::Post;

#[seeder]
pub async fn posts() -> laravel::Result<()> {
	Post::factory().count(100).create().await?;

	Ok(())
}
