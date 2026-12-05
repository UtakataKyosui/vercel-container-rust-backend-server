use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::models::{Item, ItemImage, User};
use crate::{google_drive, images};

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
    let items = Item::resources(items);
    let drive_available = google_drive::enabled() && google_drive::google_account(user.id).await?.is_some();
    let drive_connected = drive_available && google_drive::connected(user.id).await?;

    Ok(inertia::render(
        "Items/Index",
        props! {
            items,
            categories,
            driveAvailable => drive_available,
            driveConnected => drive_connected,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ItemForm>,
) -> laravel::Result<Redirect> {
    let image = normalized(form.image).await?;
    let category = normalized_category(form.category.as_deref());
    let image_version = image.as_ref().map(|_| new_version());

    let item_id = db::transaction(async |_| {
        let item = create!(Item {
            user_id: user.id,
            name: form.name.clone(),
            description: form.description.clone(),
            category,
            image_version,
            stock: form.stock,
        })
        .await?;
        if let Some(data) = &image {
            save_image(item.id, data.clone()).await?;
        }

        Ok(item.id)
    })
    .await?;

    Ok(google_drive::sync_changes(user.id, &[item_id], redirect!(index)).await)
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    let item = Item::find_for_user(user.id, id).await?.resource();

    Ok(inertia::render("Items/Show", props! { item }))
}

pub async fn edit(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    let item = Item::find_for_user(user.id, id).await?.resource();
    let categories = Item::categories_for_user(user.id).await?;

    Ok(inertia::render("Items/Edit", props! { item, categories }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<ItemForm>,
) -> laravel::Result<Redirect> {
    let mut item = Item::find_for_user(user.id, id).await?;
    let uploaded = normalized(form.image).await?;
    let category = normalized_category(form.category.as_deref());
    let image_version = match &uploaded {
        Some(_) => Some(new_version()),
        None if form.remove_image => None,
        None => item.image_version,
    };
    // An untouched stock field must not overwrite stock consumed since the form was loaded.
    let stock = if form.stock == form.stock_was {
        item.stock
    } else {
        form.stock
    };
    let item_id = item.id;

    db::transaction(async |_| {
        update!(item {
            name: form.name.clone(),
            description: form.description.clone(),
            category,
            image_version,
            stock,
        })
        .await?;
        match &uploaded {
            Some(data) => save_image(item_id, data.clone()).await?,
            None if form.remove_image => delete_image(item_id).await?,
            None => {}
        }

        Ok(())
    })
    .await?;

    Ok(google_drive::sync_changes(user.id, &[item_id], redirect!(index)).await)
}

fn normalized_category(category: Option<&str>) -> Option<String> {
    let categories = Item::parse_categories(category.unwrap_or_default());
    (!categories.is_empty()).then(|| categories.join(","))
}

/// Resizes the upload off the async runtime; bytes that are not a decodable image fail the `image` field.
async fn normalized(upload: Option<UploadedFile>) -> laravel::Result<Option<Vec<u8>>> {
    let Some(upload) = upload else { return Ok(None) };
    let bytes = upload.bytes().await?;
    let result = tokio::task::spawn_blocking(move || images::normalize(&bytes)).await?;

    match result {
        Ok(data) => Ok(Some(data)),
        Err(_) => {
            let mut errors = InvalidInput::new();
            errors.add("image", "画像を読み込めませんでした。別のファイルを選んでください。");
            Err(errors.into())
        }
    }
}

fn new_version() -> i64 {
    laravel::time::Timestamp::now().as_microsecond()
}

async fn save_image(item_id: u64, data: Vec<u8>) -> laravel::Result<()> {
    delete_image(item_id).await?;
    create!(ItemImage {
        item_id,
        content_type: images::CONTENT_TYPE,
        data,
    })
    .await?;

    Ok(())
}

async fn delete_image(item_id: u64) -> laravel::Result<()> {
    db::table("item_images")
        .filter(col("item_id").eq(item_id))
        .delete()
        .await?;

    Ok(())
}
