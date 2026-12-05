use laravel::auth::{Auth, Authenticated};
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;

use super::{google_sessions, tasks};
use crate::models::User;

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render(
        "Auth/Login",
        props! { googleLoginEnabled => google_sessions::enabled() },
    )
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(redirect!(create))
}

#[laravel::auth::page(home)]
pub async fn home(_: Authenticated<User>) -> Redirect {
    redirect!(tasks::index)
}
