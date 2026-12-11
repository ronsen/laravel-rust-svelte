use laravel::{auth::RedirectIfAuthenticated, prelude::*};

use crate::http::handlers::{auth, hello, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
	route.get("/hello", hello::show);

	route.middleware(RedirectIfAuthenticated).group(|route| {
		route.post("/login", auth::login);
	});

    route.fallback(async || laravel::abort(404));
}
