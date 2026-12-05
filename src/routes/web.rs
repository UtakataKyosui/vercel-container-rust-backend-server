use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{CacheHeaders, PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    calendar_connection, google_drive_connections, google_sessions, item_images, items, mcp_tokens, sessions,
    task_calendar_events, task_completion, task_item_preparation, task_items, task_prerequisites, tasks, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .get("/auth/google/redirect", google_sessions::create)
            .middleware(Throttle::per_minute(10).bucket("google-login"));
    });

    // Shared by sign-in and the calendar consent of a signed-in user...
    route
        .get("/auth/google/callback", google_sessions::store)
        .middleware(Throttle::per_minute(10).bucket("google-callback"));

    route.middleware(Authenticate).group(|route| {
        route.get("/workspace", sessions::home);
        route.post("/logout", sessions::destroy);
        route
            .get("/calendar/connection", calendar_connection::create)
            .middleware(Throttle::per_minute(10).bucket("calendar-connection"));
        route.get("/tasks", tasks::index);
        route.post("/tasks", tasks::store);
        route.get("/tasks/{task}/edit", tasks::edit);
        route.put("/tasks/{task}", tasks::update);
        route.put("/tasks/{task}/calendar-event", task_calendar_events::store);
        route.put("/tasks/{task}/completion", task_completion::store);
        route.delete("/tasks/{task}/completion", task_completion::destroy);
        route.post("/tasks/{task}/prerequisites", task_prerequisites::store);
        route.delete(
            "/tasks/{task}/prerequisites/{prerequisite}",
            task_prerequisites::destroy,
        );
        route.post("/tasks/{task}/items", task_items::store);
        route.delete("/tasks/{task}/items/{item}", task_items::destroy);
        route.put("/tasks/{task}/items/{item}/preparation", task_item_preparation::store);
        route.delete("/tasks/{task}/items/{item}/preparation", task_item_preparation::destroy);
        route.get("/items", items::index);
        route.post("/items", items::store);
        route
            .get("/auth/google-drive/redirect", google_drive_connections::create)
            .middleware(Throttle::per_minute(10).bucket("google-drive-redirect"));
        route
            .get("/auth/google-drive/callback", google_drive_connections::store)
            .middleware(Throttle::per_minute(10).bucket("google-drive-callback"));
        route
            .put("/items/google-drive", google_drive_connections::update)
            .middleware(Throttle::per_minute(10).bucket("google-drive-sync"));
        route.get("/items/{item}", items::show);
        route.get("/items/{item}/edit", items::edit);
        route.put("/items/{item}", items::update);
        route
            .get("/items/{item}/image", item_images::show)
            .middleware(CacheHeaders::new().private().max_age(365.days()).immutable().etag());
        route.get("/mcp-tokens", mcp_tokens::index);
        route
            .post("/mcp-tokens", mcp_tokens::store)
            .middleware(Throttle::per_minute(10).bucket("mcp-tokens"));
        route.delete("/mcp-tokens/{token}", mcp_tokens::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
