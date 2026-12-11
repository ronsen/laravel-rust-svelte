use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;

use crate::http::handlers::welcome;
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

#[laravel::auth::page(login)]
pub async fn show()-> Page {
	inertia::render("auth/Login", props! {})
}

pub async fn login(auth: Auth<User>, form: Valid<Login>) -> laravel::Result<Redirect> {
	auth.attempt(&form.email, &form.password).remember(true).await?;

	Ok(Redirect::intended(welcome::show, ()))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
	auth.logout().await?;

	inertia.clear_history();

	Ok(Redirect::to("/"))
}
