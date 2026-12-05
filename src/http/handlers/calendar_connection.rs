use laravel::auth::Authenticated;
use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

use super::tasks;
use crate::google_calendar;
use crate::models::{SocialAccount, User};

const RETURN_TASK: &str = "calendar_connection.task";

#[laravel::query]
pub struct ConnectionQuery {
    task: Option<u64>,
}

pub async fn create(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ConnectionQuery>,
    session: Session,
) -> laravel::Result<Redirect> {
    match query.task {
        Some(task) => session.put(RETURN_TASK, task),
        None => session.forget(RETURN_TASK),
    }

    // Google issues a refresh token only when it shows the consent screen...
    social::provider(Provider::GOOGLE)
        .scopes([google_calendar::SCOPE])
        .with([
            ("access_type", "offline"),
            ("prompt", "consent"),
            ("include_granted_scopes", "true"),
            ("login_hint", user.email.as_str()),
        ])
        .redirect()
}

/// Finishes a calendar consent that returned to the shared Google callback.
pub async fn finish(user: &User, profile: &social::User, session: &Session) -> laravel::Result<Redirect> {
    let message = if !profile.token.scopes.iter().any(|scope| scope == google_calendar::SCOPE) {
        "Google カレンダーへのアクセスが許可されませんでした。"
    } else if SocialAccount::connect_calendar(user, profile).await? {
        "Google カレンダーと連携しました。"
    } else {
        "ログイン中のアカウントとは別の Google アカウントのため、連携できませんでした。"
    };

    Ok(back(session).with("status", message))
}

pub fn back(session: &Session) -> Redirect {
    match session.pull::<u64>(RETURN_TASK) {
        Some(task) => redirect!(tasks::edit, task),
        None => redirect!(tasks::index),
    }
}
