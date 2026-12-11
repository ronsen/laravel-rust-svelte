use laravel::{auth::RedirectIfAuthenticated, prelude::*};

use crate::http::handlers::{auth, home};

pub fn routes(route: &mut Router) {
    route.get("/", home::index);

	route.middleware(RedirectIfAuthenticated).group(|route| {
		route.get("/login", auth::show);
		route.post("/login", auth::login);
	});

	route.post("/logout", auth::logout);

    route.fallback(async || laravel::abort(404));
}
