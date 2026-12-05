use laravel::model::{create, update};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::schemars::{self, JsonSchema};
use rmcp::{tool, tool_router};
use serde::{Deserialize, Serialize};

use super::input::{self, MAX_TITLE};
use super::{McpUser, TaskItems, ToolError, internal, not_found, sync_drive};
use crate::actions::task_completion::{self, Refused};
use crate::models::{RequiredItem, Task};

#[derive(Serialize, JsonSchema)]
pub struct TaskOutput {
    id: u64,
    title: String,
    completed: bool,
    /// Scheduled start (UTC), null when unscheduled.
    starts_at: Option<String>,
    /// Scheduled end (UTC), null when unscheduled.
    ends_at: Option<String>,
    /// True when a Google Calendar event is linked. Edits here do not update that event, and the task cannot be deleted here.
    calendar_registered: bool,
    created_at: String,
    updated_at: String,
}

impl From<Task> for TaskOutput {
    fn from(task: Task) -> Self {
        Self {
            id: task.id,
            title: task.title,
            completed: task.completed,
            starts_at: task.starts_at.map(|at| at.to_string()),
            ends_at: task.ends_at.map(|at| at.to_string()),
            calendar_registered: task.google_event_id.is_some(),
            created_at: task.created_at.to_string(),
            updated_at: task.updated_at.to_string(),
        }
    }
}

#[derive(Serialize, JsonSchema)]
pub struct Prerequisite {
    id: u64,
    title: String,
    completed: bool,
}

#[derive(Serialize, JsonSchema)]
pub struct RequiredItemOutput {
    id: u64,
    name: String,
    /// How many units completing the task consumes.
    quantity: i32,
    prepared: bool,
    /// Current stock, null when the item is not tracked.
    stock: Option<i32>,
}

impl From<RequiredItem> for RequiredItemOutput {
    fn from(item: RequiredItem) -> Self {
        Self {
            id: item.id,
            name: item.name,
            quantity: item.quantity,
            prepared: item.prepared,
            stock: item.stock,
        }
    }
}

#[derive(Serialize, JsonSchema)]
pub struct TaskDetail {
    #[serde(flatten)]
    task: TaskOutput,
    /// Tasks that must be completed first.
    prerequisites: Vec<Prerequisite>,
    /// Items the task needs.
    required_items: Vec<RequiredItemOutput>,
}

#[derive(Serialize, JsonSchema)]
pub struct TaskList {
    tasks: Vec<TaskOutput>,
}

#[derive(Serialize, JsonSchema)]
pub struct Deleted {
    id: u64,
    deleted: bool,
}

impl Deleted {
    pub fn new(id: u64) -> Self {
        Self { id, deleted: true }
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct ListTasks {
    /// Only return tasks with this completion state; omit for all tasks.
    completed: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
pub struct TaskId {
    /// Task id.
    id: u64,
}

#[derive(Deserialize, JsonSchema)]
pub struct CreateTask {
    /// Task title, 1-255 characters.
    title: String,
    /// Scheduled start, RFC 3339 with offset (e.g. 2026-12-10T09:00:00+09:00). Must be given together with ends_at.
    starts_at: Option<String>,
    /// Scheduled end, RFC 3339 with offset. Must be after starts_at.
    ends_at: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct UpdateTask {
    /// Task id.
    id: u64,
    /// New title, 1-255 characters; omit to keep.
    title: Option<String>,
    /// New scheduled start, RFC 3339 with offset; omit to keep. The resulting schedule must have both ends set or neither.
    starts_at: Option<String>,
    /// New scheduled end, RFC 3339 with offset; omit to keep.
    ends_at: Option<String>,
    /// True to remove both starts_at and ends_at. Cannot be combined with them.
    #[serde(default)]
    clear_schedule: bool,
    /// True completes the task (refused while prerequisites are incomplete, required items are unprepared, or stock is short; consumes stock of tracked required items). False reopens it (restores that stock).
    completed: Option<bool>,
}

#[tool_router(router = task_tools, vis = "pub(super)")]
impl TaskItems {
    #[tool(
        description = "List the user's tasks, newest first.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_tasks(
        &self,
        user: McpUser,
        Parameters(input): Parameters<ListTasks>,
    ) -> Result<Json<TaskList>, ToolError> {
        user.run(async {
            let mut query = Task::query().filter(Task::user_id.eq(user.id));
            if let Some(completed) = input.completed {
                query = query.filter(Task::completed.eq(completed));
            }
            let tasks = query.order_by(Task::id.desc()).get().await.map_err(internal)?;

            Ok(Json(TaskList {
                tasks: tasks.into_iter().map(TaskOutput::from).collect(),
            }))
        })
        .await
    }

    #[tool(
        description = "Get one task with its prerequisite tasks and required items.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn get_task(
        &self,
        user: McpUser,
        Parameters(input): Parameters<TaskId>,
    ) -> Result<Json<TaskDetail>, ToolError> {
        user.run(async {
            let task = find(user.id, input.id).await?;
            let prerequisites = task
                .prerequisites()
                .await
                .map_err(internal)?
                .into_iter()
                .map(|prerequisite| Prerequisite {
                    id: prerequisite.id,
                    title: prerequisite.title,
                    completed: prerequisite.completed,
                })
                .collect();
            let required_items = task
                .required_items()
                .await
                .map_err(internal)?
                .into_iter()
                .map(RequiredItemOutput::from)
                .collect();

            Ok(Json(TaskDetail {
                task: task.into(),
                prerequisites,
                required_items,
            }))
        })
        .await
    }

    #[tool(
        description = "Create a task, optionally scheduled.",
        annotations(destructive_hint = false, open_world_hint = false)
    )]
    async fn create_task(
        &self,
        user: McpUser,
        Parameters(input): Parameters<CreateTask>,
    ) -> Result<Json<TaskOutput>, ToolError> {
        let title = input::required_text("title", &input.title, MAX_TITLE)?;
        let starts_at = input::timestamp("starts_at", input.starts_at.as_deref())?;
        let ends_at = input::timestamp("ends_at", input.ends_at.as_deref())?;
        input::schedule(starts_at, ends_at)?;

        user.run(async {
            let task = create!(Task {
                user_id: user.id,
                title,
                starts_at,
                ends_at,
            })
            .await
            .map_err(internal)?;

            Ok(Json(task.into()))
        })
        .await
    }

    #[tool(
        description = "Update a task's title, schedule, or completion. Omitted fields are kept. Does not update a linked Google Calendar event.",
        annotations(idempotent_hint = true, open_world_hint = false)
    )]
    async fn update_task(
        &self,
        user: McpUser,
        Parameters(input): Parameters<UpdateTask>,
    ) -> Result<Json<TaskOutput>, ToolError> {
        if input.clear_schedule && (input.starts_at.is_some() || input.ends_at.is_some()) {
            return Err("clear_schedule cannot be combined with starts_at or ends_at".to_string());
        }
        let title = match &input.title {
            Some(title) => Some(input::required_text("title", title, MAX_TITLE)?),
            None => None,
        };
        let starts_at = input::timestamp("starts_at", input.starts_at.as_deref())?;
        let ends_at = input::timestamp("ends_at", input.ends_at.as_deref())?;

        user.run(async {
            let mut task = find(user.id, input.id).await?;
            let (starts_at, ends_at) = if input.clear_schedule {
                (None, None)
            } else {
                (starts_at.or(task.starts_at), ends_at.or(task.ends_at))
            };
            input::schedule(starts_at, ends_at)?;

            let changed = match input.completed {
                Some(true) if !task.completed => task_completion::complete(user.id, &task).await.map_err(refusal)?,
                Some(false) if task.completed => task_completion::reopen(user.id, &task).await.map_err(internal)?,
                _ => Vec::new(),
            };
            sync_drive(user.id, &changed).await;

            let title = title.unwrap_or_else(|| task.title.clone());
            update!(task {
                title,
                starts_at,
                ends_at
            })
            .await
            .map_err(internal)?;
            let task = find(user.id, input.id).await?;

            Ok(Json(task.into()))
        })
        .await
    }

    #[tool(
        description = "Delete a task and its prerequisite/item links. Refused for tasks registered in Google Calendar.",
        annotations(destructive_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    async fn delete_task(
        &self,
        user: McpUser,
        Parameters(input): Parameters<TaskId>,
    ) -> Result<Json<Deleted>, ToolError> {
        user.run(async {
            let task = find(user.id, input.id).await?;
            if task.google_event_id.is_some() {
                return Err(format!(
                    "task {} is registered in Google Calendar; deleting it here would leave its calendar event orphaned, so deletion is refused",
                    task.id
                ));
            }
            Task::query()
                .filter(Task::user_id.eq(user.id) & Task::id.eq(task.id) & Task::google_event_id.is_null())
                .delete()
                .await
                .map_err(internal)?;

            Ok(Json(Deleted::new(task.id)))
        })
        .await
    }
}

async fn find(user_id: u64, id: u64) -> Result<Task, ToolError> {
    Task::query()
        .filter(Task::user_id.eq(user_id) & Task::id.eq(id))
        .first()
        .await
        .map_err(internal)?
        .ok_or_else(|| not_found("task", id))
}

fn refusal(error: laravel::Error) -> ToolError {
    match error.downcast_ref::<Refused>() {
        Some(Refused(reason)) => format!("the task cannot be completed: {reason}"),
        None => internal(error),
    }
}
