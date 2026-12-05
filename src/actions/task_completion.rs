use laravel::db::{self, col};
use laravel::http::StatusCode;
use laravel::model::update;

use crate::models::{Item, RequiredItem, Task, TaskItem};

/// Why a task could not be completed, worded for the person who asked.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct Refused(pub String);

/// Completes the task and consumes the stock of its tracked items. Returns the items whose stock changed.
pub async fn complete(user_id: u64, task: &Task) -> laravel::Result<Vec<u64>> {
    if !task.completed
        && let Some(reason) = blocked_reason(task).await?
    {
        return Err(refused(reason));
    }

    db::transaction(async |_| {
        let mut changed = Vec::new();
        if !flip_completed(user_id, task.id, true).await? {
            return Ok(changed);
        }
        // Ordered by item so concurrent completions lock rows in the same order.
        for link in links_of(task.id).await? {
            let taken = db::table("items")
                .filter(col("user_id").eq(user_id) & col("id").eq(link.item_id) & col("stock").ge(link.quantity))
                .decrement("stock", link.quantity)
                .await?;
            if taken == 0 {
                shortage_unless_untracked(user_id, &link).await?;
            } else {
                changed.push(link.item_id);
            }
        }

        Ok(changed)
    })
    .await
}

/// Reopens the task and gives back the stock its completion consumed. Returns the items whose stock changed.
pub async fn reopen(user_id: u64, task: &Task) -> laravel::Result<Vec<u64>> {
    db::transaction(async |_| {
        let mut changed = Vec::new();
        if flip_completed(user_id, task.id, false).await? {
            for link in links_of(task.id).await? {
                let restored = db::table("items")
                    .filter(col("user_id").eq(user_id) & col("id").eq(link.item_id) & col("stock").is_not_null())
                    .increment("stock", link.quantity)
                    .await?;
                if restored != 0 {
                    changed.push(link.item_id);
                }
            }
        }

        Ok(changed)
    })
    .await
}

fn refused(reason: String) -> laravel::Error {
    laravel::Error::new(StatusCode::UNPROCESSABLE_ENTITY, Refused(reason))
}

/// A refused decrement is fine for an untracked item; otherwise it means the stock ran out meanwhile.
async fn shortage_unless_untracked(user_id: u64, link: &TaskItem) -> laravel::Result<()> {
    let item = Item::query()
        .filter(Item::user_id.eq(user_id) & Item::id.eq(link.item_id))
        .first()
        .await?;
    let Some(item) = item else {
        return Err(refused("在庫が不足しています。".to_string()));
    };
    let Some(stock) = item.stock else { return Ok(()) };

    Err(refused(format!(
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
