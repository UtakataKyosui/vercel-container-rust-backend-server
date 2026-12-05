use laravel::auth::Authenticated;
use laravel::prelude::*;

use super::tasks;
use crate::google_calendar::{self, Outcome};
use crate::models::{SocialAccount, Task, User};

pub async fn store(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let mut task = Task::find_for_user(user.id, id).await?;

    let outcome = match SocialAccount::google_for(user.id).await? {
        Some(mut account) => google_calendar::save_event(&mut account, &mut task).await?,
        None => Outcome::Disconnected,
    };
    let message = match outcome {
        Outcome::Saved => "Google カレンダーに登録しました。",
        Outcome::Unscheduled => "カレンダーに登録するには開始日時と終了日時を設定してください。",
        Outcome::Disconnected => "Google カレンダーとの連携が必要です。もう一度連携してください。",
    };

    Ok(redirect!(tasks::edit, id).with("status", message))
}
