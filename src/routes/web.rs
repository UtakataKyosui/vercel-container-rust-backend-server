use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{google_sessions, items, registration, sessions, task_completion, tasks, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(10).bucket("login"));
        route.get("/register", registration::create);
        route
            .post("/register", registration::store)
            .middleware(Throttle::per_minute(5).bucket("registration"));
        route
            .get("/auth/google/redirect", google_sessions::create)
            .middleware(Throttle::per_minute(10).bucket("google-login"));
        route
            .get("/auth/google/callback", google_sessions::store)
            .middleware(Throttle::per_minute(10).bucket("google-callback"));
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/workspace", sessions::home);
        route.post("/logout", sessions::destroy);
        route.get("/tasks", tasks::index);
        route.post("/tasks", tasks::store);
        route.get("/tasks/{task}/edit", tasks::edit);
        route.put("/tasks/{task}", tasks::update);
        route.put("/tasks/{task}/completion", task_completion::store);
        route.delete("/tasks/{task}/completion", task_completion::destroy);
        route.get("/items", items::index);
        route.post("/items", items::store);
        route.get("/items/{item}/edit", items::edit);
        route.put("/items/{item}", items::update);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
