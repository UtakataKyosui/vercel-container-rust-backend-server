use laravel::model::{create, update};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::schemars::{self, JsonSchema};
use rmcp::{tool, tool_router};
use serde::{Deserialize, Serialize};

use super::input::{self, MAX_DESCRIPTION, MAX_NAME};
use super::tasks::Deleted;
use super::{McpUser, TaskItems, ToolError, internal, not_found, sync_drive};
use crate::models::Item;

#[derive(Serialize, JsonSchema)]
pub struct ItemOutput {
    id: u64,
    name: String,
    description: Option<String>,
    /// Comma-joined categories as stored, null when uncategorized.
    category: Option<String>,
    /// The individual categories.
    categories: Vec<String>,
    /// Units in stock, null when stock is not tracked.
    stock: Option<i32>,
    has_image: bool,
    created_at: String,
    updated_at: String,
}

impl From<Item> for ItemOutput {
    fn from(item: Item) -> Self {
        Self {
            id: item.id,
            categories: Item::parse_categories(item.category.as_deref().unwrap_or_default()),
            name: item.name,
            description: item.description,
            category: item.category,
            stock: item.stock,
            has_image: item.image_version.is_some(),
            created_at: item.created_at.to_string(),
            updated_at: item.updated_at.to_string(),
        }
    }
}

#[derive(Serialize, JsonSchema)]
pub struct ItemList {
    items: Vec<ItemOutput>,
}

#[derive(Deserialize, JsonSchema)]
pub struct ListItems {
    /// Only items that have exactly this category.
    category: Option<String>,
    /// Only items whose name contains this text (case-insensitive).
    name: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct ItemId {
    /// Item id.
    id: u64,
}

#[derive(Deserialize, JsonSchema)]
pub struct CreateItem {
    /// Item name, 1-255 characters.
    name: String,
    /// Free text, up to 2000 characters.
    description: Option<String>,
    /// One or more categories separated by commas (',', '、' or '，'), up to 100 characters.
    category: Option<String>,
    /// Units in stock, 0-1000000. Omit to leave stock untracked.
    stock: Option<i32>,
}

#[derive(Deserialize, JsonSchema)]
pub struct UpdateItem {
    /// Item id.
    id: u64,
    /// New name, 1-255 characters; omit to keep.
    name: Option<String>,
    /// New description, up to 2000 characters; omit to keep.
    description: Option<String>,
    /// New categories separated by commas, up to 100 characters. Replaces all existing categories; omit to keep.
    category: Option<String>,
    /// New stock, 0-1000000; omit to keep.
    stock: Option<i32>,
    /// True to remove the description.
    #[serde(default)]
    clear_description: bool,
    /// True to remove all categories.
    #[serde(default)]
    clear_category: bool,
    /// True to stop tracking stock (sets it to null).
    #[serde(default)]
    clear_stock: bool,
}

#[tool_router(router = item_tools, vis = "pub(super)")]
impl TaskItems {
    #[tool(
        description = "List the user's items, newest first.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_items(
        &self,
        user: McpUser,
        Parameters(input): Parameters<ListItems>,
    ) -> Result<Json<ItemList>, ToolError> {
        let category = input
            .category
            .as_deref()
            .map(str::trim)
            .filter(|category| !category.is_empty());
        let name = input.name.as_deref().map(str::trim).unwrap_or_default().to_lowercase();

        user.run(async {
            let items = Item::query()
                .filter(Item::user_id.eq(user.id))
                .order_by(Item::id.desc())
                .get()
                .await
                .map_err(internal)?
                .into_iter()
                .map(ItemOutput::from)
                .filter(|item| item.name.to_lowercase().contains(&name))
                .filter(|item| category.is_none_or(|category| item.categories.iter().any(|c| c == category)))
                .collect();

            Ok(Json(ItemList { items }))
        })
        .await
    }

    #[tool(
        description = "Get one item.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn get_item(
        &self,
        user: McpUser,
        Parameters(input): Parameters<ItemId>,
    ) -> Result<Json<ItemOutput>, ToolError> {
        user.run(async { Ok(Json(find(user.id, input.id).await?.into())) })
            .await
    }

    #[tool(
        description = "Create an item. Synced to Google Drive when the user has connected it.",
        annotations(destructive_hint = false, open_world_hint = false)
    )]
    async fn create_item(
        &self,
        user: McpUser,
        Parameters(input): Parameters<CreateItem>,
    ) -> Result<Json<ItemOutput>, ToolError> {
        let name = input::required_text("name", &input.name, MAX_NAME)?;
        let description = input::optional_text("description", input.description.as_deref(), MAX_DESCRIPTION)?;
        let category = input::category(input.category.as_deref())?;
        let stock = input::stock(input.stock)?;

        user.run(async {
            let item = create!(Item {
                user_id: user.id,
                name,
                description,
                category,
                image_version: None::<i64>,
                stock,
            })
            .await
            .map_err(internal)?;
            sync_drive(user.id, &[item.id]).await;

            Ok(Json(item.into()))
        })
        .await
    }

    #[tool(
        description = "Update an item. Omitted fields are kept; use the clear_* flags to remove a value. Synced to Google Drive when the user has connected it.",
        annotations(idempotent_hint = true, open_world_hint = false)
    )]
    async fn update_item(
        &self,
        user: McpUser,
        Parameters(input): Parameters<UpdateItem>,
    ) -> Result<Json<ItemOutput>, ToolError> {
        if input.clear_description && input.description.is_some() {
            return Err("clear_description cannot be combined with description".to_string());
        }
        if input.clear_category && input.category.is_some() {
            return Err("clear_category cannot be combined with category".to_string());
        }
        if input.clear_stock && input.stock.is_some() {
            return Err("clear_stock cannot be combined with stock".to_string());
        }
        let name = match &input.name {
            Some(name) => Some(input::required_text("name", name, MAX_NAME)?),
            None => None,
        };
        let description = match &input.description {
            Some(description) => Some(input::optional_text("description", Some(description), MAX_DESCRIPTION)?),
            None if input.clear_description => Some(None),
            None => None,
        };
        let category = match &input.category {
            Some(category) => Some(input::category(Some(category))?),
            None if input.clear_category => Some(None),
            None => None,
        };
        let stock = match input.stock {
            Some(stock) => Some(input::stock(Some(stock))?),
            None if input.clear_stock => Some(None),
            None => None,
        };

        user.run(async {
            let mut item = find(user.id, input.id).await?;
            update!(item {
                name: name.unwrap_or_else(|| item.name.clone()),
                description: description.unwrap_or_else(|| item.description.clone()),
                category: category.unwrap_or_else(|| item.category.clone()),
                stock: stock.unwrap_or(item.stock),
            })
            .await
            .map_err(internal)?;
            sync_drive(user.id, &[item.id]).await;
            let item = find(user.id, input.id).await?;

            Ok(Json(item.into()))
        })
        .await
    }

    #[tool(
        description = "Delete an item, its image, and its links to tasks (tasks that required it no longer do). Its Google Drive files are left in place.",
        annotations(destructive_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    async fn delete_item(
        &self,
        user: McpUser,
        Parameters(input): Parameters<ItemId>,
    ) -> Result<Json<Deleted>, ToolError> {
        user.run(async {
            let item = find(user.id, input.id).await?;
            Item::query()
                .filter(Item::user_id.eq(user.id) & Item::id.eq(item.id))
                .delete()
                .await
                .map_err(internal)?;

            Ok(Json(Deleted::new(item.id)))
        })
        .await
    }
}

async fn find(user_id: u64, id: u64) -> Result<Item, ToolError> {
    Item::query()
        .filter(Item::user_id.eq(user_id) & Item::id.eq(id))
        .first()
        .await
        .map_err(internal)?
        .ok_or_else(|| not_found("item", id))
}
