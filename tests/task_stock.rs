use app::models::{Item, Task, TaskItem, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn task_needing(user: &User, title: &str, stock: i32, quantity: i32) -> laravel::Result<(Task, Item)> {
    let task = create!(Task {
        user_id: user.id,
        title: title.to_string(),
    })
    .await?;
    let item = item(user, "封筒", stock).await?;
    link(&task, &item, quantity).await?;
    Ok((task, item))
}

async fn item(user: &User, name: &str, stock: i32) -> laravel::Result<Item> {
    create!(Item {
        user_id: user.id,
        name: name.to_string(),
        stock,
    })
    .await
}

async fn link(task: &Task, item: &Item, quantity: i32) -> laravel::Result<()> {
    create!(TaskItem {
        task_id: task.id,
        item_id: item.id,
        prepared: true,
        quantity,
    })
    .await?;
    Ok(())
}

async fn stock_of(item: &Item) -> laravel::Result<i32> {
    Ok(stock_state(item).await?.expect("item tracks stock"))
}

async fn stock_state(item: &Item) -> laravel::Result<Option<i32>> {
    Ok(Item::query().filter(Item::id.eq(item.id)).first_or_fail().await?.stock)
}

async fn untracked_item(user: &User, name: &str) -> laravel::Result<Item> {
    create!(Item {
        user_id: user.id,
        name: name.to_string(),
    })
    .await
}

async fn completed(task: &Task) -> laravel::Result<bool> {
    Ok(Task::query()
        .filter(Task::id.eq(task.id))
        .first_or_fail()
        .await?
        .completed)
}

#[laravel::test]
async fn completing_a_task_uses_up_the_required_stock(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (task, envelope) = task_needing(&owner, "申請する", 10, 3).await?;
    let stamp = item(&owner, "切手", 5).await?;
    link(&task, &stamp, 2).await?;

    app.put(format!("/tasks/{}/completion", task.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");

    assert!(completed(&task).await?);
    assert_eq!(stock_of(&envelope).await?, 7);
    assert_eq!(stock_of(&stamp).await?, 3);

    Ok(())
}

#[laravel::test]
async fn completing_twice_does_not_use_stock_twice(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (task, envelope) = task_needing(&owner, "申請する", 10, 3).await?;
    let completion = format!("/tasks/{}/completion", task.id);

    app.put(&completion)
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");
    app.put(&completion)
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");

    assert_eq!(stock_of(&envelope).await?, 7);

    Ok(())
}

#[laravel::test]
async fn insufficient_stock_blocks_completion_and_changes_nothing(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (task, envelope) = task_needing(&owner, "申請する", 2, 3).await?;
    let stamp = item(&owner, "切手", 9).await?;
    link(&task, &stamp, 1).await?;

    app.put(format!("/tasks/{}/completion", task.id))
        .acting_as(&owner)
        .await
        .assert_invalid(&["completed"]);

    assert!(!completed(&task).await?);
    assert_eq!(stock_of(&envelope).await?, 2);
    assert_eq!(stock_of(&stamp).await?, 9);

    Ok(())
}

#[laravel::test]
async fn a_failed_decrement_rolls_back_the_completion_and_earlier_decrements(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (task, envelope) = task_needing(&owner, "申請する", 5, 2).await?;
    // A link to someone else's item (the UI cannot create one) passes the pre-check
    // but must fail the owner-scoped decrement after the first item was already taken.
    let theirs = item(&other, "他人の切手", 9).await?;
    link(&task, &theirs, 1).await?;

    app.put(format!("/tasks/{}/completion", task.id))
        .acting_as(&owner)
        .await
        .assert_invalid(&["completed"]);

    assert!(!completed(&task).await?);
    assert_eq!(stock_of(&envelope).await?, 5);
    assert_eq!(stock_of(&theirs).await?, 9);

    Ok(())
}

#[laravel::test]
async fn undoing_completion_restores_stock_once(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (task, envelope) = task_needing(&owner, "申請する", 10, 3).await?;
    let completion = format!("/tasks/{}/completion", task.id);

    app.delete(&completion)
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");
    assert_eq!(stock_of(&envelope).await?, 10);

    app.put(&completion).acting_as(&owner).await;
    assert_eq!(stock_of(&envelope).await?, 7);

    app.delete(&completion)
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");
    app.delete(&completion)
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");
    assert!(!completed(&task).await?);
    assert_eq!(stock_of(&envelope).await?, 10);

    Ok(())
}

#[laravel::test]
async fn other_users_stock_is_never_touched(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (task, _) = task_needing(&owner, "申請する", 10, 3).await?;
    let theirs = item(&other, "他人の封筒", 10).await?;

    app.post(format!("/tasks/{}/items", task.id))
        .acting_as(&owner)
        .form([("item_id", theirs.id.to_string())])
        .await
        .assert_invalid(&["item_id"]);
    app.put(format!("/tasks/{}/completion", task.id))
        .acting_as(&owner)
        .await;
    app.put(format!("/tasks/{}/completion", task.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.delete(format!("/tasks/{}/completion", task.id))
        .acting_as(&other)
        .await
        .assert_not_found();

    assert_eq!(stock_of(&theirs).await?, 10);
    assert!(completed(&task).await?);

    Ok(())
}

#[laravel::test]
async fn item_quantity_defaults_to_one_and_is_validated(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let task = create!(Task {
        user_id: owner.id,
        title: "申請する".to_string(),
    })
    .await?;
    let envelope = item(&owner, "封筒", 100).await?;
    let stamp = item(&owner, "切手", 100).await?;
    let path = format!("/tasks/{}/items", task.id);

    for bad in ["0", "-1", "10001", "abc"] {
        app.post(&path)
            .acting_as(&owner)
            .form([("item_id", envelope.id.to_string()), ("quantity", bad.to_string())])
            .await
            .assert_invalid(&["quantity"]);
    }

    app.post(&path)
        .acting_as(&owner)
        .form([("item_id", envelope.id.to_string())])
        .await
        .assert_redirect_to(format!("/tasks/{}/edit", task.id));
    app.post(&path)
        .acting_as(&owner)
        .form([("item_id", stamp.id.to_string()), ("quantity", "12".to_string())])
        .await
        .assert_redirect_to(format!("/tasks/{}/edit", task.id));

    app.get(format!("/tasks/{}/edit", task.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("required_items.0.quantity", 1)
        .equals("required_items.0.stock", 100)
        .equals("required_items.1.quantity", 12)
        .has_count("available_items", 0);

    Ok(())
}

#[laravel::test]
async fn readiness_lists_short_items_and_makes_the_task_wait(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (short, _) = task_needing(&owner, "足りないタスク", 2, 5).await?;
    task_needing(&owner, "足りているタスク", 5, 5).await?;

    app.get("/tasks")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("actionable", 1)
        .has_count("waiting", 1)
        .equals("waiting.0.id", short.id)
        .equals("waiting.0.short_items.0.name", "封筒")
        .equals("waiting.0.short_items.0.quantity", 5)
        .equals("waiting.0.short_items.0.stock", 2)
        .has_count("waiting.0.missing_items", 0);

    Ok(())
}

#[laravel::test]
async fn untracked_items_never_block_decrement_or_restore(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (task, tracked) = task_needing(&owner, "申請する", 4, 2).await?;
    let loose = untracked_item(&owner, "メモ").await?;
    link(&task, &loose, 5).await?;

    app.put(format!("/tasks/{}/completion", task.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");
    assert!(completed(&task).await?);
    assert_eq!(stock_of(&tracked).await?, 2);
    assert_eq!(stock_state(&loose).await?, None);

    app.delete(format!("/tasks/{}/completion", task.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");
    assert_eq!(stock_of(&tracked).await?, 4);
    assert_eq!(stock_state(&loose).await?, None);

    Ok(())
}

#[laravel::test]
async fn untracked_items_are_never_short(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let task = create!(Task {
        user_id: owner.id,
        title: "書く".to_string(),
    })
    .await?;
    let loose = untracked_item(&owner, "メモ").await?;
    link(&task, &loose, 9).await?;

    app.get("/tasks")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("actionable.0.id", task.id)
        .equals("waiting", json!([]));

    Ok(())
}

#[laravel::test]
async fn required_items_of_a_completed_task_cannot_change(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (task, envelope) = task_needing(&owner, "申請する", 4, 2).await?;
    let stamp = untracked_item(&owner, "切手").await?;

    app.put(format!("/tasks/{}/completion", task.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");

    app.post(format!("/tasks/{}/items", task.id))
        .acting_as(&owner)
        .form([("item_id", stamp.id.to_string())])
        .await
        .assert_invalid(&["item_id"]);
    app.delete(format!("/tasks/{}/items/{}", task.id, envelope.id))
        .acting_as(&owner)
        .await
        .assert_invalid(&["item_id"]);

    app.delete(format!("/tasks/{}/completion", task.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");
    assert_eq!(stock_of(&envelope).await?, 4);

    Ok(())
}
