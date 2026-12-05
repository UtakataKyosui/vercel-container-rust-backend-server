use laravel::auth::Authenticated;
use laravel::auth::social;
use laravel::model::row;
use laravel::prelude::*;

use super::items;
use crate::google_drive;
use crate::models::{GoogleDriveConnection, User};

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let Some(account) = google_drive::google_account(user.id).await? else {
        return Ok(not_google_user());
    };
    social::provider(google_drive::PROVIDER)
        .with([
            ("access_type", "offline"),
            ("prompt", "consent"),
            ("login_hint", account.provider_id.as_str()),
        ])
        .redirect()
}

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let Some(account) = google_drive::google_account(user.id).await? else {
        return Ok(not_google_user());
    };
    let profile = match social::user(google_drive::PROVIDER).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => {
            return Ok(redirect!(items::index).with("drive_status", "Google Drive との連携をキャンセルしました。"));
        }
        Err(_) => {
            return Ok(redirect!(items::index).with("drive_status", "Google Drive と連携できませんでした。"));
        }
    };

    if profile.id != account.provider_id {
        return Ok(not_google_user());
    }
    let Some(refresh_token) = profile.token.refresh.filter(|token| !token.is_empty()) else {
        return Ok(missing_permission());
    };
    if !profile.token.scopes.iter().any(|scope| scope == google_drive::SCOPE) {
        return Ok(missing_permission());
    }

    GoogleDriveConnection::upsert(
        [row!(GoogleDriveConnection {
            user_id: user.id,
            refresh_token,
        })],
        [GoogleDriveConnection::user_id],
        [GoogleDriveConnection::refresh_token],
    )
    .await?;

    Ok(sync_all(user.id).await)
}

pub async fn update(Authenticated(user): Authenticated<User>) -> Redirect {
    sync_all(user.id).await
}

fn not_google_user() -> Redirect {
    redirect!(items::index).with(
        "drive_status",
        "ログインに使う Google アカウントで Drive を連携してください。",
    )
}

fn missing_permission() -> Redirect {
    redirect!(items::index).with(
        "drive_status",
        "Google Drive へのアクセスを許可してから再試行してください。",
    )
}

async fn sync_all(user_id: u64) -> Redirect {
    let message = match google_drive::sync(user_id, None).await {
        Ok(true) => "Google Drive にアイテムを同期しました。",
        Ok(false) => "先に Google Drive と連携してください。",
        Err(error) => {
            tracing::warn!(user_id, %error, "could not sync items to Google Drive");
            "Google Drive に同期できませんでした。再試行するか、Google Drive と再連携してください。"
        }
    };
    redirect!(items::index).with("drive_status", message)
}
