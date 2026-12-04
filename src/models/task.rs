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
}

impl Task {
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
        let prepared: HashMap<u64, bool> = links.iter().map(|link| (link.item_id, link.prepared)).collect();

        Ok(items
            .into_iter()
            .map(|item| RequiredItem {
                prepared: prepared[&item.id],
                id: item.id,
                name: item.name,
            })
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
