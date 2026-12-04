use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Item, User};

#[laravel::input(fills = Item)]
#[validate(authenticated)]
pub struct ItemForm {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let items = Item::query()
        .filter(Item::user_id.eq(user.id))
        .order_by(Item::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Items/Index", props! { items }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ItemForm>,
) -> laravel::Result<Redirect> {
    create!(Item {
        user_id: user.id,
        ..form
    })
    .await?;
    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    let item = Item::find_for_user(user.id, id).await?;
    Ok(inertia::render("Items/Edit", props! { item }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<ItemForm>,
) -> laravel::Result<Redirect> {
    let mut item = Item::find_for_user(user.id, id).await?;
    update!(item { ..form }).await?;
    Ok(redirect!(index))
}
