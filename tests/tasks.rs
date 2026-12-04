use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_manage_their_tasks_after_reloading(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.get("/tasks").await.assert_redirect_to("/login");
    app.get("/tasks")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Tasks/Index")
        .equals("tasks", json!([]));

    app.post("/tasks")
        .acting_as(&owner)
        .form([("title", "書類を印刷する")])
        .await
        .assert_redirect_to("/tasks");

    let list = app.get("/tasks").acting_as(&owner).await;
    let page = list.assert_inertia();
    page.equals("tasks.0.title", "書類を印刷する")
        .equals("tasks.0.completed", false);
    let id = page.prop("tasks.0.id").and_then(|id| id.as_u64()).expect("task ID");
    let task = format!("/tasks/{id}");
    let edit = format!("{task}/edit");
    let completion = format!("{task}/completion");

    app.get(&edit)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Tasks/Edit")
        .equals("task.title", "書類を印刷する");
    app.put(&task)
        .acting_as(&owner)
        .form([("title", "申請書を印刷する")])
        .await
        .assert_redirect_to("/tasks");

    app.put(&completion)
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");
    let list = app.get("/tasks").acting_as(&owner).await;
    let page = list.assert_inertia();
    page.equals("tasks.0.title", "申請書を印刷する")
        .equals("tasks.0.completed", true);

    app.delete(&completion)
        .acting_as(&owner)
        .await
        .assert_redirect_to("/tasks");
    app.get("/tasks")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("tasks.0.completed", false);

    Ok(())
}

#[laravel::test]
async fn task_forms_validate_and_scope_records_to_the_owner(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&owner)
        .form([("title", "   ")])
        .await
        .assert_invalid(&["title"]);
    app.post("/tasks")
        .acting_as(&owner)
        .form([("title", "封筒を用意する"), ("user_id", &other.id.to_string())])
        .await
        .assert_redirect_to("/tasks");

    let list = app.get("/tasks").acting_as(&owner).await;
    let page = list.assert_inertia();
    let id = page.prop("tasks.0.id").and_then(|id| id.as_u64()).expect("task ID");
    let task = format!("/tasks/{id}");
    let edit = format!("{task}/edit");
    let completion = format!("{task}/completion");

    app.get("/tasks")
        .acting_as(&other)
        .await
        .assert_inertia()
        .equals("tasks", json!([]));
    app.get(&edit).acting_as(&other).await.assert_not_found();
    app.put(&task)
        .acting_as(&other)
        .form([("title", "差し替え")])
        .await
        .assert_not_found();
    app.put(&completion).acting_as(&other).await.assert_not_found();
    app.delete(&completion).acting_as(&other).await.assert_not_found();

    app.put(&task)
        .acting_as(&owner)
        .form([("title", "")])
        .await
        .assert_invalid(&["title"]);
    app.get(&edit)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("task.title", "封筒を用意する")
        .equals("task.completed", false);

    Ok(())
}
