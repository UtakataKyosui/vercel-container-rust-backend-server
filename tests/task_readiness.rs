use app::models::{Item, Task, TaskItem, TaskPrerequisite, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn task(user: &User, title: &str) -> laravel::Result<Task> {
    create!(Task {
        user_id: user.id,
        title: title.to_string(),
    })
    .await
}

async fn require_item(task: &Task, user: &User, name: &str, prepared: bool) -> laravel::Result<Item> {
    let item = create!(Item {
        user_id: user.id,
        name: name.to_string(),
        stock: 1,
    })
    .await?;
    create!(TaskItem {
        task_id: task.id,
        item_id: item.id,
        prepared,
    })
    .await?;
    Ok(item)
}

async fn depend(task: &Task, prerequisite: &Task) -> laravel::Result<()> {
    create!(TaskPrerequisite {
        task_id: task.id,
        prerequisite_id: prerequisite.id,
    })
    .await?;
    Ok(())
}

#[laravel::test]
async fn waiting_tasks_show_unfinished_prerequisites_and_unprepared_items(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let print = task(&owner, "書類を印刷する").await?;
    let sign = task(&owner, "署名する").await?;
    let apply = task(&owner, "申請する").await?;
    depend(&apply, &print).await?;
    depend(&apply, &sign).await?;
    require_item(&apply, &owner, "封筒", false).await?;
    require_item(&apply, &owner, "切手", true).await?;
    app.put(format!("/tasks/{}/completion", sign.id))
        .acting_as(&owner)
        .await;

    app.get("/tasks")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("actionable.0.title", "書類を印刷する")
        .equals("waiting.0.title", "申請する")
        .equals("waiting.0.waiting_on.0.title", "書類を印刷する")
        .equals("waiting.0.missing_items.0.name", "封筒")
        .has_count("waiting.0.waiting_on", 1)
        .has_count("waiting.0.missing_items", 1)
        .has_count("actionable", 1)
        .has_count("waiting", 1);

    Ok(())
}

#[laravel::test]
async fn tasks_without_conditions_are_all_actionable(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    task(&owner, "電話する").await?;
    task(&owner, "買い物に行く").await?;
    let third = task(&owner, "掃除する").await?;
    let done = task(&owner, "終えたタスク").await?;
    require_item(&third, &owner, "雑巾", true).await?;
    app.put(format!("/tasks/{}/completion", done.id))
        .acting_as(&owner)
        .await;

    app.get("/tasks")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("waiting", json!([]))
        .equals("actionable.0.title", "電話する")
        .equals("actionable.1.title", "買い物に行く")
        .equals("actionable.2.title", "掃除する")
        .has_count("actionable", 3);

    Ok(())
}

#[laravel::test]
async fn reopening_a_prerequisite_makes_the_dependent_wait_again(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let print = task(&owner, "書類を印刷する").await?;
    let apply = task(&owner, "申請する").await?;
    depend(&apply, &print).await?;
    let completion = format!("/tasks/{}/completion", print.id);

    app.put(&completion).acting_as(&owner).await;
    app.get("/tasks")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("actionable.0.title", "申請する")
        .equals("waiting", json!([]));

    app.delete(&completion).acting_as(&owner).await;
    app.get("/tasks")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("actionable.0.title", "書類を印刷する")
        .has_count("actionable", 1)
        .equals("waiting.0.title", "申請する")
        .equals("waiting.0.waiting_on.0.title", "書類を印刷する");

    Ok(())
}

#[laravel::test]
async fn readiness_never_includes_other_users_tasks(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let mine = task(&owner, "自分のタスク").await?;
    let theirs = task(&other, "他人のタスク").await?;
    let theirs_blocked = task(&other, "他人の待ちタスク").await?;
    depend(&theirs_blocked, &theirs).await?;
    require_item(&theirs_blocked, &other, "他人の品物", false).await?;
    depend(&mine, &theirs).await?;

    app.get("/tasks")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("actionable.0.title", "自分のタスク")
        .has_count("actionable", 1)
        .equals("waiting", json!([]));

    Ok(())
}

#[laravel::test]
async fn waiting_tasks_cannot_be_completed_until_their_conditions_are_met(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let print = task(&owner, "書類を印刷する").await?;
    let apply = task(&owner, "申請する").await?;
    depend(&apply, &print).await?;
    let envelope = require_item(&apply, &owner, "封筒", false).await?;
    let completion = format!("/tasks/{}/completion", apply.id);

    app.put(&completion)
        .acting_as(&owner)
        .await
        .assert_invalid(&["completed"]);

    app.put(format!("/tasks/{}/completion", print.id))
        .acting_as(&owner)
        .await;
    app.put(&completion)
        .acting_as(&owner)
        .await
        .assert_invalid(&["completed"]);

    app.put(format!("/tasks/{}/items/{}/preparation", apply.id, envelope.id))
        .acting_as(&owner)
        .await;
    app.put(&completion)
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");
    app.get("/tasks")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("waiting", json!([]))
        .equals("actionable", json!([]));

    Ok(())
}

#[laravel::test]
async fn reopening_a_prerequisite_keeps_completed_dependents_completed(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let print = task(&owner, "書類を印刷する").await?;
    let apply = task(&owner, "申請する").await?;
    depend(&apply, &print).await?;

    app.put(format!("/tasks/{}/completion", print.id))
        .acting_as(&owner)
        .await;
    app.put(format!("/tasks/{}/completion", apply.id))
        .acting_as(&owner)
        .await;
    app.delete(format!("/tasks/{}/completion", print.id))
        .acting_as(&owner)
        .await;

    app.get("/tasks")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("waiting", json!([]))
        .has_count("actionable", 1);

    Ok(())
}
