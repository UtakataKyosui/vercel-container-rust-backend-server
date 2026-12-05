use std::collections::{HashMap, HashSet};

use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serialize;

use super::{Item, TaskItem, TaskPrerequisite};

#[model]
pub struct Task {
    pub id: u64,
    #[serde(skip)]
    pub user_id: u64,
    pub title: String,
    #[default]
    pub completed: bool,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    #[serde(skip)]
    pub google_event_id: Option<String>,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}

/// An item a task needs, with whether it is prepared for that task.
#[derive(Debug, Clone, Serialize)]
pub struct RequiredItem {
    pub id: u64,
    pub name: String,
    pub prepared: bool,
    pub quantity: i32,
    /// None when the item is not tracked.
    pub stock: Option<i32>,
}

impl RequiredItem {
    fn new(item: &Item, link: &TaskItem) -> Self {
        Self {
            id: item.id,
            name: item.name.clone(),
            prepared: link.prepared,
            quantity: link.quantity,
            stock: item.stock,
        }
    }

    pub fn is_short(&self) -> bool {
        self.stock.is_some_and(|stock| stock < self.quantity)
    }
}

/// A task's title, kept small so it can name what another task is waiting on.
#[derive(Debug, Clone, Serialize)]
pub struct TaskSummary {
    pub id: u64,
    pub title: String,
}

/// An unfinished task and the reasons it cannot be started yet.
#[derive(Debug, Clone, Serialize)]
pub struct WaitingTask {
    pub id: u64,
    pub title: String,
    pub waiting_on: Vec<TaskSummary>,
    pub missing_items: Vec<RequiredItem>,
    pub short_items: Vec<RequiredItem>,
}

/// The user's unfinished tasks split into those ready to start and those waiting.
#[derive(Debug, Clone, Serialize)]
pub struct Readiness {
    pub actionable: Vec<Task>,
    pub waiting: Vec<WaitingTask>,
}

impl Task {
    /// Loads everything in a fixed number of queries so a long task list does not cost one per task.
    pub async fn readiness_for_user(user_id: u64) -> laravel::Result<Readiness> {
        let tasks = Self::query()
            .filter(Self::user_id.eq(user_id))
            .order_by(Self::id.asc())
            .get()
            .await?;
        let ids: Vec<u64> = tasks.iter().map(|task| task.id).collect();

        let mut prerequisites_of: HashMap<u64, Vec<u64>> = HashMap::new();
        for edge in TaskPrerequisite::query()
            .filter(TaskPrerequisite::task_id.is_in(&ids))
            .get()
            .await?
        {
            prerequisites_of
                .entry(edge.task_id)
                .or_default()
                .push(edge.prerequisite_id);
        }

        let open_ids: Vec<u64> = tasks
            .iter()
            .filter(|task| !task.completed)
            .map(|task| task.id)
            .collect();
        let links = TaskItem::query()
            .filter(TaskItem::task_id.is_in(&open_ids))
            .order_by(TaskItem::id.asc())
            .get()
            .await?;
        let item_ids: Vec<u64> = links.iter().map(|link| link.item_id).collect();
        let items: HashMap<u64, Item> = Item::query()
            .filter(Item::user_id.eq(user_id) & Item::id.is_in(&item_ids))
            .get()
            .await?
            .into_iter()
            .map(|item| (item.id, item))
            .collect();
        let mut required_of: HashMap<u64, Vec<RequiredItem>> = HashMap::new();
        for link in links {
            if let Some(item) = items.get(&link.item_id) {
                required_of
                    .entry(link.task_id)
                    .or_default()
                    .push(RequiredItem::new(item, &link));
            }
        }

        // Resolved against the user's own tasks, so a link to anyone else's task never shows up.
        let open: HashMap<u64, &Task> = tasks
            .iter()
            .filter(|task| !task.completed)
            .map(|task| (task.id, task))
            .collect();

        let mut actionable = Vec::new();
        let mut waiting = Vec::new();
        for task in tasks.iter().filter(|task| !task.completed) {
            let mut waiting_on: Vec<TaskSummary> = prerequisites_of
                .get(&task.id)
                .into_iter()
                .flatten()
                .filter_map(|id| open.get(id))
                .map(|prerequisite| TaskSummary {
                    id: prerequisite.id,
                    title: prerequisite.title.clone(),
                })
                .collect();
            waiting_on.sort_by_key(|prerequisite| prerequisite.id);
            let required = required_of.remove(&task.id).unwrap_or_default();
            let missing_items: Vec<_> = required.iter().filter(|item| !item.prepared).cloned().collect();
            let short_items: Vec<_> = required.into_iter().filter(RequiredItem::is_short).collect();

            if waiting_on.is_empty() && missing_items.is_empty() && short_items.is_empty() {
                actionable.push(task.clone());
            } else {
                waiting.push(WaitingTask {
                    id: task.id,
                    title: task.title.clone(),
                    waiting_on,
                    missing_items,
                    short_items,
                });
            }
        }

        Ok(Readiness { actionable, waiting })
    }

    pub async fn find_for_user(user_id: u64, id: u64) -> laravel::Result<Self> {
        Self::query()
            .filter(Self::user_id.eq(user_id) & Self::id.eq(id))
            .first_or_fail()
            .await
    }

    pub async fn owned_by(user_id: u64, id: u64) -> laravel::Result<bool> {
        Self::query()
            .filter(Self::user_id.eq(user_id) & Self::id.eq(id))
            .exists()
            .await
    }

    pub async fn prerequisites(&self) -> laravel::Result<Vec<Task>> {
        self.prerequisites_where(None).await
    }

    pub async fn incomplete_prerequisites(&self) -> laravel::Result<Vec<Task>> {
        self.prerequisites_where(Some(false)).await
    }

    pub async fn required_items(&self) -> laravel::Result<Vec<RequiredItem>> {
        let links = TaskItem::query().filter(TaskItem::task_id.eq(self.id)).get().await?;
        let ids: Vec<u64> = links.iter().map(|link| link.item_id).collect();
        let items = Item::query()
            .filter(Item::id.is_in(&ids))
            .order_by(Item::id.asc())
            .get()
            .await?;
        let links: HashMap<u64, &TaskItem> = links.iter().map(|link| (link.item_id, link)).collect();

        Ok(items
            .iter()
            .map(|item| RequiredItem::new(item, links[&item.id]))
            .collect())
    }

    pub async fn unprepared_items(&self) -> laravel::Result<Vec<RequiredItem>> {
        Ok(self
            .required_items()
            .await?
            .into_iter()
            .filter(|item| !item.prepared)
            .collect())
    }

    /// Tasks that depend on this one, directly or indirectly. Making any of them
    /// (or the task itself) a prerequisite would close a loop.
    pub async fn dependent_ids(&self) -> laravel::Result<HashSet<u64>> {
        let task_ids = Self::query()
            .filter(Self::user_id.eq(self.user_id))
            .pluck(Self::id)
            .await?;
        let edges = TaskPrerequisite::query()
            .filter(TaskPrerequisite::task_id.is_in(&task_ids))
            .get()
            .await?;

        let mut dependents_of: HashMap<u64, Vec<u64>> = HashMap::new();
        for edge in edges {
            dependents_of
                .entry(edge.prerequisite_id)
                .or_default()
                .push(edge.task_id);
        }

        let mut dependents = HashSet::new();
        let mut pending = vec![self.id];
        while let Some(id) = pending.pop() {
            for &dependent in dependents_of.get(&id).into_iter().flatten() {
                if dependents.insert(dependent) {
                    pending.push(dependent);
                }
            }
        }

        Ok(dependents)
    }

    async fn prerequisites_where(&self, completed: Option<bool>) -> laravel::Result<Vec<Task>> {
        let ids = TaskPrerequisite::query()
            .filter(TaskPrerequisite::task_id.eq(self.id))
            .pluck(TaskPrerequisite::prerequisite_id)
            .await?;
        let mut query = Self::query().filter(Self::id.is_in(&ids));
        if let Some(completed) = completed {
            query = query.filter(Self::completed.eq(completed));
        }
        query.order_by(Self::id.asc()).get().await
    }
}
