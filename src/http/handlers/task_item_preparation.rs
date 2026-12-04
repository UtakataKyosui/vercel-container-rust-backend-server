use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use super::tasks;
use crate::models::{Task, TaskItem, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((id, item_id)): Params<(u64, u64)>,
) -> laravel::Result<Redirect> {
    set_prepared(user.id, id, item_id, true).await
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((id, item_id)): Params<(u64, u64)>,
) -> laravel::Result<Redirect> {
    set_prepared(user.id, id, item_id, false).await
}

async fn set_prepared(user_id: u64, id: u64, item_id: u64, prepared: bool) -> laravel::Result<Redirect> {
    let task = Task::find_for_user(user_id, id).await?;
    let affected = update!(TaskItem::query().filter(TaskItem::task_id.eq(task.id) & TaskItem::item_id.eq(item_id)) {
        prepared,
    })
    .await?;
    if affected == 0 {
        return Err(laravel::abort(404));
    }

    Ok(redirect!(tasks::edit, id))
}
