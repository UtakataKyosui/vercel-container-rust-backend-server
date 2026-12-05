use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use super::tasks;
use crate::actions::task_completion::{self, Refused};
use crate::google_drive;
use crate::models::{Task, User};

pub async fn store(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let task = Task::find_for_user(user.id, id).await?;
    let changed = task_completion::complete(user.id, &task)
        .await
        .map_err(completion_error)?;

    Ok(google_drive::sync_changes(user.id, &changed, redirect!(tasks::index)).await)
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let task = Task::find_for_user(user.id, id).await?;
    let changed = task_completion::reopen(user.id, &task).await?;

    Ok(google_drive::sync_changes(user.id, &changed, redirect!(tasks::index)).await)
}

fn completion_error(error: laravel::Error) -> laravel::Error {
    let Some(Refused(reason)) = error.downcast_ref::<Refused>() else {
        return error;
    };
    let mut errors = InvalidInput::new();
    errors.add("completed", reason.clone());
    errors.into()
}
