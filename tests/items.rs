use app::models::User;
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
