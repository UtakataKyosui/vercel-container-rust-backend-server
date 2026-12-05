use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::models::{Item, ItemImage, User};

pub async fn show(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Response> {
    let item = Item::find_for_user(user.id, id).await?;
    let image = ItemImage::query()
        .filter(ItemImage::item_id.eq(item.id))
        .first_or_fail()
        .await?;

    Ok(image
        .data
        .with_header("content-type", image.content_type)
        .into_response())
}
