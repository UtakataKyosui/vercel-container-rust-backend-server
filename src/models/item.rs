use std::collections::BTreeSet;

use laravel::model::model;
use laravel::storage;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::config::services::ItemImages;

#[model]
pub struct Item {
    pub id: u64,
    #[serde(skip)]
    pub user_id: u64,
    pub name: String,
    pub description: Option<String>,
    pub category: Option<String>,
    #[serde(skip)]
    pub image_path: Option<String>,
    /// NULL means the item is not tracked, so it never limits a task.
    pub stock: Option<i32>,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}

#[derive(Serialize)]
pub struct ItemResource {
    id: u64,
    name: String,
    description: Option<String>,
    category: Option<String>,
    image_url: Option<String>,
    stock: Option<i32>,
}

impl Item {
    pub async fn find_for_user(user_id: u64, id: u64) -> laravel::Result<Self> {
        Self::query()
            .filter(Self::user_id.eq(user_id) & Self::id.eq(id))
            .first_or_fail()
            .await
    }

    pub async fn categories_for_user(user_id: u64) -> laravel::Result<BTreeSet<String>> {
        Ok(Self::query()
            .filter(Self::user_id.eq(user_id) & Self::category.is_not_null())
            .pluck(Self::category)
            .await?
            .into_iter()
            .flatten()
            .filter(|category| !category.is_empty())
            .collect())
    }

    pub fn image_disk_name() -> String {
        laravel::config().section::<ItemImages>().disk.clone()
    }

    pub async fn resource(self) -> laravel::Result<ItemResource> {
        let image_url = match &self.image_path {
            Some(path) => Some(storage::disk(&Self::image_disk_name())?.url(path).await?),
            None => None,
        };

        Ok(ItemResource {
            id: self.id,
            name: self.name,
            description: self.description,
            category: self.category,
            image_url,
            stock: self.stock,
        })
    }

    pub async fn resources(items: Vec<Self>) -> laravel::Result<Vec<ItemResource>> {
        let mut resources = Vec::with_capacity(items.len());
        for item in items {
            resources.push(item.resource().await?);
        }

        Ok(resources)
    }
}
