use laravel::{
    auth::{Authenticate, RedirectIfAuthenticated}, prelude::*, routing::{Action, resource},
};

use crate::http::handlers::{auth, home, posts};

pub fn routes(route: &mut Router) {
    route.get("/", home::index);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show);
        route.post("/login", auth::login);
    });

    route.post("/logout", auth::logout);

    resource!(posts).middleware_for(
        [
            Action::Create,
            Action::Store,
            Action::Edit,
            Action::Update,
            Action::Destroy,
        ],
        Authenticate,
    );

    route.fallback(async || laravel::abort(404));
}
