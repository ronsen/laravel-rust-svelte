use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;

use crate::http::handlers::hello;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
	#[transform(lowercase)]
	#[validate(required, email)]
	email: String,
	#[validate(required)]
	password: Password,
}

pub async fn login(auth: Auth<User>, form: Valid<Login>) -> laravel::Result<Redirect> {
	auth.attempt(&form.email, &form.password).remember(true).await?;

	Ok(Redirect::intended(hello::show, ()))
}
