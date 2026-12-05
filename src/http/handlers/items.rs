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
    /// Stock the edit form was loaded with; unchanged stock is not written back.
    stock_was: Option<i32>,
    #[serde(default)]
    remove_image: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let items = Item::query()
        .filter(Item::user_id.eq(user.id))
        .order_by(Item::id.desc())
        .get()
        .await?;
    let categories = Item::categories_for_user(user.id).await?;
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

    let created = create!(Item {
        user_id: user.id,
        name: form.name,
        description: form.description,
        category: form.category,
        image_path: image_path.clone(),
        stock: form.stock,
    })
    .await;
    if let Err(error) = created {
        discard_image(image_path).await;
        return Err(error);
    }

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    let item = Item::find_for_user(user.id, id).await?.resource().await?;
    let categories = Item::categories_for_user(user.id).await?;

    Ok(inertia::render("Items/Edit", props! { item, categories }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<ItemForm>,
) -> laravel::Result<Redirect> {
    let mut item = Item::find_for_user(user.id, id).await?;
    let previous_path = item.image_path.clone();
    let uploaded = match form.image {
        Some(image) => Some(image.store("items").disk(Item::image_disk_name()).await?),
        None => None,
    };
    let image_path = match &uploaded {
        Some(path) => Some(path.clone()),
        None if form.remove_image => None,
        None => previous_path.clone(),
    };
    // An untouched stock field must not overwrite stock consumed since the form was loaded.
    let stock = if form.stock == form.stock_was {
        item.stock
    } else {
        form.stock
    };

    let updated = update!(item {
        name: form.name,
        description: form.description,
        category: form.category,
        image_path: image_path.clone(),
        stock,
    })
    .await;
    if let Err(error) = updated {
        discard_image(uploaded).await;
        return Err(error);
    }

    if image_path != previous_path {
        discard_image(previous_path).await;
    }

    Ok(redirect!(index))
}

/// Cleaning up a stored file must never fail a request whose database work already settled.
async fn discard_image(path: Option<String>) {
    let Some(path) = path else { return };
    let deleted = match storage::disk(&Item::image_disk_name()) {
        Ok(disk) => disk.delete(&path).await,
        Err(error) => Err(error),
    };
    if let Err(error) = deleted {
        tracing::warn!(%error, path, "could not delete item image");
    }
}
