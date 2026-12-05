use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use super::tasks;
use crate::models::{Item, Task, TaskItem, User};

#[laravel::input]
#[validate(authenticated)]
pub struct TaskItemForm {
    #[validate(required)]
    item_id: u64,
    #[validate(min_value(1), max_value(10000))]
    quantity: Option<i32>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<TaskItemForm>,
) -> laravel::Result<Redirect> {
    let task = Task::find_for_user(user.id, id).await?;
    refuse_if_completed(&task)?;
    let item_id = form.item_id;

    let owned = Item::query()
        .filter(Item::user_id.eq(user.id) & Item::id.eq(item_id))
        .exists()
        .await?;
    let linked = TaskItem::query()
        .filter(TaskItem::task_id.eq(task.id) & TaskItem::item_id.eq(item_id))
        .exists()
        .await?;
    let message = if !owned {
        Some("選択したアイテムは存在しません。")
    } else if linked {
        Some("このアイテムはすでに追加されています。")
    } else {
        None
    };
    if let Some(message) = message {
        let mut errors = InvalidInput::new();
        errors.add("item_id", message);
        return Err(errors.into());
    }

    create!(TaskItem {
        task_id: task.id,
        item_id,
        quantity: form.quantity.unwrap_or(1),
    })
    .await?;
    Ok(redirect!(tasks::edit, id))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((id, item_id)): Params<(u64, u64)>,
) -> laravel::Result<Redirect> {
    let task = Task::find_for_user(user.id, id).await?;
    refuse_if_completed(&task)?;
    let removed = TaskItem::query()
        .filter(TaskItem::task_id.eq(task.id) & TaskItem::item_id.eq(item_id))
        .delete()
        .await?;
    if removed == 0 {
        return Err(laravel::abort(404));
    }

    Ok(redirect!(tasks::edit, id))
}

/// Completion took stock for exactly these items, so undoing must give back the same ones.
fn refuse_if_completed(task: &Task) -> laravel::Result<()> {
    if task.completed {
        let mut errors = InvalidInput::new();
        errors.add("item_id", "完了済みのタスクの必要なアイテムは変更できません。");
        return Err(errors.into());
    }

    Ok(())
}
