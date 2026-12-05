use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;

use serde::Serialize;

use crate::models::{Item, Readiness, SocialAccount, Task, User};

#[derive(Serialize)]
struct AvailableItem {
    id: u64,
    name: String,
    stock: Option<i32>,
}

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct TaskForm {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required_with(ends_at), label = "開始日時")]
    starts_at: Option<Timestamp>,
    #[validate(required_with(starts_at), after(starts_at), label = "終了日時")]
    ends_at: Option<Timestamp>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tasks = Task::query()
        .filter(Task::user_id.eq(user.id))
        .order_by(Task::id.desc())
        .get()
        .await?;

    let Readiness { actionable, waiting } = Task::readiness_for_user(user.id).await?;

    Ok(inertia::render("Tasks/Index", props! { tasks, actionable, waiting }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<TaskForm>,
) -> laravel::Result<Redirect> {
    create!(Task {
        user_id: user.id,
        ..form
    })
    .await?;
    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    let task = Task::find_for_user(user.id, id).await?;
    let prerequisites = task.prerequisites().await?;
    let required_items = task.required_items().await?;

    let blocked = task.dependent_ids().await?;
    let available_prerequisites = Task::query()
        .filter(Task::user_id.eq(user.id) & Task::id.ne(task.id))
        .order_by(Task::id.asc())
        .get()
        .await?
        .into_iter()
        .filter(|candidate| {
            !blocked.contains(&candidate.id) && prerequisites.iter().all(|linked| linked.id != candidate.id)
        })
        .collect::<Vec<_>>();
    let available_items = Item::query()
        .filter(Item::user_id.eq(user.id))
        .order_by(Item::id.asc())
        .get()
        .await?
        .into_iter()
        .filter(|candidate| required_items.iter().all(|linked| linked.id != candidate.id))
        .map(|item| AvailableItem {
            id: item.id,
            name: item.name,
            stock: item.stock,
        })
        .collect::<Vec<_>>();

    let calendar_connected = SocialAccount::google_for(user.id)
        .await?
        .is_some_and(|account| account.has_calendar_access());
    let calendar_registered = task.google_event_id.is_some();

    Ok(inertia::render(
        "Tasks/Edit",
        props! {
            task,
            prerequisites,
            available_prerequisites,
            required_items,
            available_items,
            calendar_connected,
            calendar_registered,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<TaskForm>,
) -> laravel::Result<Redirect> {
    let mut task = Task::find_for_user(user.id, id).await?;
    update!(task { ..form }).await?;
    Ok(redirect!(index))
}
