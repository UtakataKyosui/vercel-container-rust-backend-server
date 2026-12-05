use std::collections::BTreeSet;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;

use crate::models::{Item, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ItemForm {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[validate(max_length(100))]
    category: Option<String>,
    #[validate(min_value(0), max_value(1_000_000))]
    stock: Option<i32>,
    #[validate(image, max_kilobytes(2048))]
    image: Option<UploadedFile>,
    #[serde(default)]
    remove_image: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let items = Item::query()
        .filter(Item::user_id.eq(user.id))
        .order_by(Item::id.desc())
        .get()
        .await?;
    let categories = Item::query()
        .filter(Item::user_id.eq(user.id) & Item::category.is_not_null())
        .pluck(Item::category)
        .await?
        .into_iter()
        .flatten()
        .filter(|category| !category.is_empty())
        .collect::<BTreeSet<_>>();
    let items = Item::resources(items).await?;

    Ok(inertia::render("Items/Index", props! { items, categories }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ItemForm>,
) -> laravel::Result<Redirect> {
    let image_path = match form.image {
        Some(image) => Some(image.store("items").disk(Item::image_disk_name()).await?),
        None => None,
    };

    create!(Item {
        user_id: user.id,
        name: form.name,
        description: form.description,
        category: form.category,
        image_path,
        stock: form.stock.unwrap_or_default(),
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    let item = Item::find_for_user(user.id, id).await?.resource().await?;

    Ok(inertia::render("Items/Edit", props! { item }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<ItemForm>,
) -> laravel::Result<Redirect> {
    let mut item = Item::find_for_user(user.id, id).await?;
    let previous_path = item.image_path.clone();
    let replaced = form.image.is_some();
    let image_path = match form.image {
        Some(image) => Some(image.store("items").disk(Item::image_disk_name()).await?),
        None if form.remove_image => None,
        None => previous_path.clone(),
    };
    let stock = form.stock.unwrap_or(item.stock);

    update!(item {
        name: form.name,
        description: form.description,
        category: form.category,
        image_path: image_path.clone(),
        stock,
    })
    .await?;

    if let Some(previous) = previous_path.filter(|_| replaced || image_path.is_none()) {
        storage::disk(&Item::image_disk_name())?.delete(&previous).await?;
    }

    Ok(redirect!(index))
}
