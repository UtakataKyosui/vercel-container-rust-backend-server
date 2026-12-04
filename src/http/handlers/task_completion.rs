use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use super::tasks;
use crate::models::{Task, User};

pub async fn store(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    set_completed(user.id, id, true).await
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    set_completed(user.id, id, false).await
}

async fn set_completed(user_id: u64, id: u64, completed: bool) -> laravel::Result<Redirect> {
    let affected = update!(Task::query().filter(Task::user_id.eq(user_id) & Task::id.eq(id)) {
        completed,
    })
    .await?;
    if affected == 0 {
        return Err(laravel::abort(404));
    }

    Ok(redirect!(tasks::index))
}
