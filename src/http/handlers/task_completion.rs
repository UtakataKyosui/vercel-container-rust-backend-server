use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use super::tasks;
use crate::google_drive;
use crate::models::{Item, RequiredItem, Task, TaskItem, User};

pub async fn store(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let task = Task::find_for_user(user.id, id).await?;
    if !task.completed
        && let Some(message) = blocked_reason(&task).await?
    {
        return Err(completion_error(message));
    }

    let changed = db::transaction(async |_| {
        let mut changed = Vec::new();
        if !flip_completed(user.id, id, true).await? {
            return Ok(changed);
        }
        // Ordered by item so concurrent completions lock rows in the same order.
        for link in links_of(id).await? {
            let taken = db::table("items")
                .filter(col("user_id").eq(user.id) & col("id").eq(link.item_id) & col("stock").ge(link.quantity))
                .decrement("stock", link.quantity)
                .await?;
            if taken == 0 {
                shortage_unless_untracked(user.id, &link).await?;
            } else {
                changed.push(link.item_id);
            }
        }

        Ok(changed)
    })
    .await?;

    Ok(google_drive::sync_changes(user.id, &changed, redirect!(tasks::index)).await)
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    Task::find_for_user(user.id, id).await?;

    let changed = db::transaction(async |_| {
        let mut changed = Vec::new();
        if flip_completed(user.id, id, false).await? {
            for link in links_of(id).await? {
                let restored = db::table("items")
                    .filter(col("user_id").eq(user.id) & col("id").eq(link.item_id) & col("stock").is_not_null())
                    .increment("stock", link.quantity)
                    .await?;
                if restored != 0 {
                    changed.push(link.item_id);
                }
            }
        }

        Ok(changed)
    })
    .await?;

    Ok(google_drive::sync_changes(user.id, &changed, redirect!(tasks::index)).await)
}

fn completion_error(message: String) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add("completed", message);
    errors.into()
}

/// A refused decrement is fine for an untracked item; otherwise it means the stock ran out meanwhile.
async fn shortage_unless_untracked(user_id: u64, link: &TaskItem) -> laravel::Result<()> {
    let item = Item::query()
        .filter(Item::user_id.eq(user_id) & Item::id.eq(link.item_id))
        .first()
        .await?;
    let Some(item) = item else {
        return Err(completion_error("在庫が不足しています。".to_string()));
    };
    let Some(stock) = item.stock else { return Ok(()) };

    Err(completion_error(format!(
        "在庫が不足しています: {}（必要{} / 在庫{}）",
        item.name, link.quantity, stock
    )))
}

/// Only the transition itself returns true, so stock moves exactly once per completion.
async fn flip_completed(user_id: u64, id: u64, completed: bool) -> laravel::Result<bool> {
    let affected = update!(
        Task::query().filter(Task::user_id.eq(user_id) & Task::id.eq(id) & Task::completed.eq(!completed)) {
            completed,
        }
    )
    .await?;

    Ok(affected == 1)
}

async fn links_of(task_id: u64) -> laravel::Result<Vec<TaskItem>> {
    TaskItem::query()
        .filter(TaskItem::task_id.eq(task_id))
        .order_by(TaskItem::item_id.asc())
        .get()
        .await
}

async fn blocked_reason(task: &Task) -> laravel::Result<Option<String>> {
    let mut reasons = Vec::new();
    let prerequisites = task.incomplete_prerequisites().await?;
    if !prerequisites.is_empty() {
        let titles: Vec<_> = prerequisites
            .iter()
            .map(|prerequisite| prerequisite.title.as_str())
            .collect();
        reasons.push(format!("先行タスクが未完了です: {}", titles.join("、")));
    }
    let items = task.unprepared_items().await?;
    if !items.is_empty() {
        let names: Vec<_> = items.iter().map(|item| item.name.as_str()).collect();
        reasons.push(format!("品物が未準備です: {}", names.join("、")));
    }

    let short: Vec<_> = task
        .required_items()
        .await?
        .into_iter()
        .filter(RequiredItem::is_short)
        .map(|item| {
            format!(
                "{}（必要{} / 在庫{}）",
                item.name,
                item.quantity,
                item.stock.unwrap_or_default()
            )
        })
        .collect();
    if !short.is_empty() {
        reasons.push(format!("在庫が不足しています: {}", short.join("、")));
    }

    Ok((!reasons.is_empty()).then(|| reasons.join(" / ")))
}
