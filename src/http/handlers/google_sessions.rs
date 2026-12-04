use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

use super::sessions;
use crate::models::{SocialAccount, User};

pub fn enabled() -> bool {
    laravel::config().social.client(Provider::GOOGLE.as_str()).is_some()
}

pub async fn create() -> laravel::Result<Redirect> {
    social::redirect(Provider::GOOGLE)
}

pub async fn store(auth: Auth<User>) -> laravel::Result<Redirect> {
    let profile = match social::user(Provider::GOOGLE).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => {
            return Ok(redirect!(sessions::create).with("status", "Google ログインをキャンセルしました。"));
        }
        Err(error) => return Err(error.into()),
    };
    let Some(user) = SocialAccount::sign_in(&profile).await? else {
        return Ok(redirect!(sessions::create).with(
            "status",
            "Google でアカウントを作成できませんでした。確認済みのメールアドレスが必要です。すでに登録済みの場合は、メールアドレスとパスワードでログインしてください。",
        ));
    };

    auth.login(&user).await?;
    Ok(Redirect::intended(sessions::home, ()))
}
