use app::models::{Item, ItemImage, User};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_create_and_edit_items_after_reloading(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.get("/items").await.assert_redirect_to("/login");
    app.get("/items")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Items/Index")
        .equals("items", json!([]));

    app.post("/items")
        .acting_as(&owner)
        .form([("name", "封筒")])
        .await
        .assert_redirect_to("/items");

    let list = app.get("/items").acting_as(&owner).await;
    let page = list.assert_inertia();
    page.equals("items.0.name", "封筒");
    let id = page.prop("items.0.id").and_then(|id| id.as_u64()).expect("item ID");
    let item = format!("/items/{id}");
    let edit = format!("{item}/edit");

    app.get(&edit)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Items/Edit")
        .equals("item.name", "封筒");
    app.put(&item)
        .acting_as(&owner)
        .form([("name", "長形3号封筒")])
        .await
        .assert_redirect_to("/items");
    app.get("/items")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("items.0.name", "長形3号封筒");

    Ok(())
}

#[laravel::test]
async fn item_forms_validate_and_scope_records_to_the_owner(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.post("/items")
        .acting_as(&owner)
        .form([("name", "   ")])
        .await
        .assert_invalid(&["name"]);
    app.post("/items")
        .acting_as(&owner)
        .form([("name", "切手"), ("user_id", &other.id.to_string())])
        .await
        .assert_redirect_to("/items");

    let list = app.get("/items").acting_as(&owner).await;
    let page = list.assert_inertia();
    let id = page.prop("items.0.id").and_then(|id| id.as_u64()).expect("item ID");
    let item = format!("/items/{id}");
    let edit = format!("{item}/edit");

    app.get("/items")
        .acting_as(&other)
        .await
        .assert_inertia()
        .equals("items", json!([]));
    app.get(&edit).acting_as(&other).await.assert_not_found();
    app.put(&item)
        .acting_as(&other)
        .form([("name", "差し替え")])
        .await
        .assert_not_found();

    app.put(&item)
        .acting_as(&owner)
        .form([("name", "")])
        .await
        .assert_invalid(&["name"]);
    app.get(&edit)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("item.name", "切手");

    Ok(())
}

#[laravel::test]
async fn items_store_details_and_suggest_categories(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.post("/items")
        .acting_as(&owner)
        .form([
            ("name", "封筒"),
            ("description", "長形3号"),
            ("category", " 文房具、発送, 文房具 "),
            ("stock", "12"),
        ])
        .await
        .assert_redirect_to("/items");
    app.post("/items")
        .acting_as(&owner)
        .form([("name", "ペン"), ("category", "文房具")])
        .await
        .assert_redirect_to("/items");
    app.post("/items")
        .acting_as(&owner)
        .form([("name", "糊"), ("category", "")])
        .await
        .assert_redirect_to("/items");
    app.post("/items")
        .acting_as(&other)
        .form([("name", "他人の品"), ("category", "秘密")])
        .await
        .assert_redirect_to("/items");

    let list = app.get("/items").acting_as(&owner).await;
    let page = list.assert_inertia();
    page.equals("categories", json!(["文房具", "発送"]));
    page.equals("items.2.name", "封筒");
    page.equals("items.2.description", "長形3号");
    page.equals("items.2.category", "文房具,発送");
    page.equals("items.2.categories", json!(["文房具", "発送"]));
    page.equals("items.2.stock", 12);
    page.equals("items.2.image_url", json!(null));
    page.equals("items.1.stock", json!(null));
    page.equals("items.0.category", json!(null));

    Ok(())
}

#[laravel::test]
async fn existing_categories_can_be_removed_individually(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let item = create!(Item {
        user_id: owner.id,
        name: "封筒",
        category: "テスト, test, テスト",
    })
    .await?;
    let url = format!("/items/{}", item.id);

    app.get(format!("{url}/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("item.categories", json!(["テスト", "test"]))
        .equals("categories", json!(["test", "テスト"]));

    app.put(&url)
        .acting_as(&owner)
        .form([("name", "封筒"), ("category", "test")])
        .await
        .assert_redirect_to("/items");
    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("item.categories", json!(["test"]));

    app.put(&url)
        .acting_as(&owner)
        .form([("name", "封筒"), ("category", "")])
        .await
        .assert_redirect_to("/items");
    assert_eq!(Item::find_for_user(owner.id, item.id).await?.category, None);

    Ok(())
}

#[laravel::test]
async fn item_stock_must_be_a_non_negative_number(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.post("/items")
        .acting_as(&owner)
        .form([("name", "切手"), ("stock", "-1")])
        .await
        .assert_invalid(&["stock"]);
    app.post("/items")
        .acting_as(&owner)
        .form([("name", "切手"), ("stock", "1000001")])
        .await
        .assert_invalid(&["stock"]);

    Ok(())
}

#[laravel::test]
async fn item_images_are_stored_in_the_database_replaced_and_removed(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.post("/items")
        .acting_as(&owner)
        .attach("image", Attachment::fake("memo.txt", 1))
        .form([("name", "封筒")])
        .await
        .assert_invalid(&["image"]);
    app.post("/items")
        .acting_as(&owner)
        .attach("image", Attachment::fake_image("big.png", 10, 10))
        .form([("name", "封筒")])
        .await
        .assert_redirect_to("/items");

    let list = app.get("/items").acting_as(&owner).await;
    let page = list.assert_inertia();
    let id = page.prop("items.0.id").and_then(|id| id.as_u64()).expect("item ID");
    let first_url = page
        .prop("items.0.image_url")
        .and_then(|url| url.as_str().map(str::to_owned))
        .expect("image URL");
    assert!(first_url.starts_with(&format!("/items/{id}/image?v=")));
    assert_eq!(stored_images(id).await?, 1);

    app.get(&first_url)
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_header("content-type", "image/jpeg")
        .assert_header_contains("cache-control", "private")
        .assert_header_present("etag");

    let url = format!("/items/{id}");
    app.put(&url)
        .acting_as(&owner)
        .attach("image", Attachment::fake_image("new.png", 20, 20))
        .form([("name", "封筒")])
        .await
        .assert_redirect_to("/items");
    let list = app.get("/items").acting_as(&owner).await;
    let second_url = list
        .assert_inertia()
        .prop("items.0.image_url")
        .and_then(|url| url.as_str().map(str::to_owned))
        .expect("replaced image URL");
    assert_ne!(first_url, second_url);
    assert_eq!(stored_images(id).await?, 1);

    app.put(&url)
        .acting_as(&owner)
        .form([("name", "封筒"), ("stock", "3")])
        .await
        .assert_redirect_to("/items");
    let kept = Item::find_for_user(owner.id, id).await?;
    assert_eq!(kept.stock, Some(3));
    assert_eq!(stored_images(id).await?, 1);
    let list = app.get("/items").acting_as(&owner).await;
    list.assert_inertia().equals("items.0.image_url", second_url.as_str());

    app.put(&url)
        .acting_as(&owner)
        .form([("name", "封筒"), ("remove_image", "true")])
        .await
        .assert_redirect_to("/items");
    assert!(Item::find_for_user(owner.id, id).await?.image_version.is_none());
    assert_eq!(stored_images(id).await?, 0);
    app.get(&second_url).acting_as(&owner).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn item_images_are_only_served_to_their_owner(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    app.post("/items")
        .acting_as(&owner)
        .attach("image", Attachment::fake_image("big.png", 10, 10))
        .form([("name", "封筒")])
        .await
        .assert_redirect_to("/items");
    let id = Item::query().first_or_fail().await?.id;
    let image = format!("/items/{id}/image");

    app.get(&image).await.assert_redirect_to("/login");
    app.get(&image).acting_as(&other).await.assert_not_found();
    app.get(&image).acting_as(&owner).await.assert_ok();

    Ok(())
}

async fn stored_images(item_id: u64) -> laravel::Result<u64> {
    ItemImage::query().filter(ItemImage::item_id.eq(item_id)).count().await
}

#[laravel::test]
async fn saving_a_stale_edit_form_keeps_stock_that_changed_meanwhile(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/items")
        .acting_as(&owner)
        .form([("name", "封筒"), ("stock", "5")])
        .await
        .assert_redirect_to("/items");
    let list = app.get("/items").acting_as(&owner).await;
    let id = list
        .assert_inertia()
        .prop("items.0.id")
        .and_then(|id| id.as_u64())
        .expect("item ID");
    let url = format!("/items/{id}");

    // A task completion used 3 after the form loaded with stock 5.
    let mut item = Item::find_for_user(owner.id, id).await?;
    update!(item { stock: 2 }).await?;

    app.put(&url)
        .acting_as(&owner)
        .form([("name", "長形封筒"), ("stock", "5"), ("stock_was", "5")])
        .await
        .assert_redirect_to("/items");
    let saved = Item::find_for_user(owner.id, id).await?;
    assert_eq!(saved.name, "長形封筒");
    assert_eq!(saved.stock, Some(2));

    app.put(&url)
        .acting_as(&owner)
        .form([("name", "長形封筒"), ("stock", "9"), ("stock_was", "5")])
        .await
        .assert_redirect_to("/items");
    assert_eq!(Item::find_for_user(owner.id, id).await?.stock, Some(9));

    app.put(&url)
        .acting_as(&owner)
        .form([("name", "長形封筒"), ("stock", ""), ("stock_was", "9")])
        .await
        .assert_redirect_to("/items");
    assert_eq!(Item::find_for_user(owner.id, id).await?.stock, None);

    app.get(format!("{url}/edit"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("categories", json!([]));

    Ok(())
}

#[laravel::test]
async fn item_detail_shows_the_item_to_its_owner_only(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    app.post("/items")
        .acting_as(&owner)
        .attach("image", Attachment::fake_image("big.png", 10, 10))
        .form([("name", "封筒"), ("description", "長形3号"), ("stock", "5")])
        .await
        .assert_redirect_to("/items");
    let id = Item::query().first_or_fail().await?.id;
    let detail = format!("/items/{id}");

    app.get(&detail).await.assert_redirect_to("/login");
    app.get(&detail).acting_as(&other).await.assert_not_found();

    let response = app.get(&detail).acting_as(&owner).await;
    let page = response.assert_inertia();
    page.component("Items/Show");
    page.equals("item.name", "封筒");
    page.equals("item.description", "長形3号");
    page.equals("item.stock", 5);
    assert!(
        page.prop("item.image_url")
            .and_then(|url| url.as_str().map(|url| url.starts_with(&format!("/items/{id}/image"))))
            .unwrap_or(false)
    );

    Ok(())
}
