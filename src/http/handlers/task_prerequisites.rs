use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use super::tasks;
use crate::models::{Task, TaskPrerequisite, User};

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

    let message = if !Task::owned_by(user.id, prerequisite_id).await? {
        Some("選択したタスクは存在しません。")
    } else if prerequisite_id == task.id {
        Some("タスク自身を先行タスクにはできません。")
    } else if already_linked(task.id, prerequisite_id).await? {
        Some("このタスクはすでに先行タスクに追加されています。")
    } else if task.dependent_ids().await?.contains(&prerequisite_id) {
        Some("このタスクを先行タスクにすると、依存関係が循環します。")
    } else {
        None
    };
    if let Some(message) = message {
        let mut errors = InvalidInput::new();
        errors.add("prerequisite_id", message);
        return Err(errors.into());
    }

    create!(TaskPrerequisite {
        task_id: task.id,
        prerequisite_id,
    })
    .await?;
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

async fn already_linked(task_id: u64, prerequisite_id: u64) -> laravel::Result<bool> {
    TaskPrerequisite::query()
        .filter(TaskPrerequisite::task_id.eq(task_id) & TaskPrerequisite::prerequisite_id.eq(prerequisite_id))
        .exists()
        .await
}
