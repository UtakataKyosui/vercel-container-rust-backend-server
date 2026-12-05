use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use super::tasks;
use crate::models::{Task, TaskPrerequisite, User};

const ALREADY_LINKED: &str = "このタスクはすでに先行タスクに追加されています。";

#[laravel::input]
#[validate(authenticated)]
pub struct PrerequisiteForm {
    #[validate(required)]
    prerequisite_id: u64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<PrerequisiteForm>,
) -> laravel::Result<Redirect> {
    let task = Task::find_for_user(user.id, id).await?;
    let prerequisite_id = form.prerequisite_id;

    let outcome = db::transaction(async |_| {
        lock_user_dependencies(user.id).await?;
        if let Some(message) = rejection(&task, user.id, prerequisite_id).await? {
            return Ok(Some(message));
        }
        create!(TaskPrerequisite {
            task_id: task.id,
            prerequisite_id,
        })
        .await?;
        Ok(None)
    })
    .await;

    let message = match outcome {
        Ok(message) => message,
        Err(error) if db::is_unique_violation(&error) => Some(ALREADY_LINKED),
        Err(error) => return Err(error),
    };
    if let Some(message) = message {
        let mut errors = InvalidInput::new();
        errors.add("prerequisite_id", message);
        return Err(errors.into());
    }

    Ok(redirect!(tasks::edit, id))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((id, prerequisite_id)): Params<(u64, u64)>,
) -> laravel::Result<Redirect> {
    let task = Task::find_for_user(user.id, id).await?;
    let removed = TaskPrerequisite::query()
        .filter(TaskPrerequisite::task_id.eq(task.id) & TaskPrerequisite::prerequisite_id.eq(prerequisite_id))
        .delete()
        .await?;
    if removed == 0 {
        return Err(laravel::abort(404));
    }

    Ok(redirect!(tasks::edit, id))
}

/// Serializes dependency changes per user so that concurrent requests cannot
/// each pass the cycle check and then both insert.
async fn lock_user_dependencies(user_id: u64) -> laravel::Result<()> {
    db::query!("SELECT id FROM users WHERE id = {user_id} FOR NO KEY UPDATE")
        .select()
        .await?;
    Ok(())
}

async fn rejection(task: &Task, user_id: u64, prerequisite_id: u64) -> laravel::Result<Option<&'static str>> {
    Ok(if !Task::owned_by(user_id, prerequisite_id).await? {
        Some("選択したタスクは存在しません。")
    } else if prerequisite_id == task.id {
        Some("タスク自身を先行タスクにはできません。")
    } else if already_linked(task.id, prerequisite_id).await? {
        Some(ALREADY_LINKED)
    } else if task.dependent_ids().await?.contains(&prerequisite_id) {
        Some("このタスクを先行タスクにすると、依存関係が循環します。")
    } else {
        None
    })
}

async fn already_linked(task_id: u64, prerequisite_id: u64) -> laravel::Result<bool> {
    TaskPrerequisite::query()
        .filter(TaskPrerequisite::task_id.eq(task_id) & TaskPrerequisite::prerequisite_id.eq(prerequisite_id))
        .exists()
        .await
}
