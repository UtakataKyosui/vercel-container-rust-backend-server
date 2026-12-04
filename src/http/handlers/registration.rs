use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use super::{google_sessions, sessions};
use crate::models::User;

#[laravel::input(fills = User)]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password(min = 12), confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render(
        "Auth/Register",
        props! { googleLoginEnabled => google_sessions::enabled() },
    )
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Registration>) -> laravel::Result<Redirect> {
    let user = create!(User { ..form }).await?;
    auth.login(&user).await?;
    Ok(redirect!(sessions::home))
}
