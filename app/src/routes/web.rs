use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{panel, panel_datos, sessions};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
    });

    // En el grupo web para leer la sesión: el rol decide qué datos salen...
    route.get("/api/panel", panel_datos::show);

    route.get("/{seccion?}", panel::show);

    route.fallback(async || laravel::abort(404));
}
