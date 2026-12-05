use std::collections::BTreeSet;

use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serialize;

#[model]
pub struct Item {
    pub id: u64,
    #[serde(skip)]
    pub user_id: u64,
    pub name: String,
    pub description: Option<String>,
    pub category: Option<String>,
    /// Changes with every upload so a replaced image gets a new URL; NULL means no image.
    #[serde(skip)]
    pub image_version: Option<i64>,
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
    categories: Vec<String>,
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
            .flat_map(|category| Self::parse_categories(&category))
            .collect())
    }

    pub fn parse_categories(category: &str) -> Vec<String> {
        let mut categories = Vec::new();
        for name in category.split([',', '、', '，']).map(str::trim) {
            if !name.is_empty() && !categories.iter().any(|existing| existing == name) {
                categories.push(name.to_owned());
            }
        }
        categories
    }

    pub fn resource(self) -> ItemResource {
        let image_url = self
            .image_version
            .map(|version| format!("/items/{}/image?v={version}", self.id));

        ItemResource {
            id: self.id,
            name: self.name,
            description: self.description,
            categories: Self::parse_categories(self.category.as_deref().unwrap_or_default()),
            category: self.category,
            image_url,
            stock: self.stock,
        }
    }

    pub fn resources(items: Vec<Self>) -> Vec<ItemResource> {
        items.into_iter().map(Self::resource).collect()
    }
}
