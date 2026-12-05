use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

use super::{calendar_connection, sessions};
use crate::models::{SocialAccount, User};

pub fn enabled() -> bool {
    laravel::config().social.client(Provider::GOOGLE.as_str()).is_some()
}

pub async fn create() -> laravel::Result<Redirect> {
    social::redirect(Provider::GOOGLE)
}

pub async fn store(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let current = auth.user().await?;
    let profile = match social::user(Provider::GOOGLE).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) if current.is_some() => {
            return Ok(
                calendar_connection::back(&session).with("status", "Google カレンダーとの連携をキャンセルしました。")
            );
        }
        Err(social::Error::Denied) => {
            return Ok(redirect!(sessions::create).with("status", "Google ログインをキャンセルしました。"));
        }
        Err(error) => return Err(error.into()),
    };
    if let Some(user) = current {
        return calendar_connection::finish(&user, &profile, &session).await;
    }

    let Some(user) = SocialAccount::sign_in(&profile).await? else {
        return Ok(redirect!(sessions::create).with(
            "status",
            "Google でログインできませんでした。Google で確認済みのメールアドレスが必要です。",
        ));
    };

    auth.login(&user).await?;
    Ok(Redirect::intended(sessions::home, ()))
}
