use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use super::tasks;
use crate::models::{Task, User};

pub async fn store(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let task = Task::find_for_user(user.id, id).await?;
    if let Some(message) = blocked_reason(&task).await? {
        let mut errors = InvalidInput::new();
        errors.add("completed", message);
        return Err(errors.into());
    }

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

    Ok((!reasons.is_empty()).then(|| reasons.join(" / ")))
}
