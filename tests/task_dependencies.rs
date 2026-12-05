use app::models::{Item, Task, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn task(user: &User, title: &str) -> laravel::Result<Task> {
    create!(Task {
        user_id: user.id,
        title: title.to_string(),
    })
    .await
}

async fn item(user: &User, name: &str) -> laravel::Result<Item> {
    create!(Item {
        user_id: user.id,
        name: name.to_string(),
    })
    .await
}

#[laravel::test]
async fn prerequisites_can_be_added_and_removed(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let apply = task(&owner, "申請する").await?;
    let print = task(&owner, "書類を印刷する").await?;
    let sign = task(&owner, "署名する").await?;
    let prerequisites = format!("/tasks/{}/prerequisites", apply.id);
    let edit = format!("/tasks/{}/edit", apply.id);

    app.get(&edit)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("prerequisites", json!([]));

    for prerequisite in [&print, &sign] {
        app.post(&prerequisites)
            .acting_as(&owner)
            .form([("prerequisite_id", prerequisite.id.to_string())])
            .await
            .assert_redirect_to(&edit);
    }
    app.get(&edit)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("prerequisites.0.title", "書類を印刷する")
        .equals("prerequisites.1.title", "署名する")
        .equals("available_prerequisites", json!([]));

    app.delete(format!("{prerequisites}/{}", print.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to(&edit);
    let page = app.get(&edit).acting_as(&owner).await;
    page.assert_inertia()
        .equals("prerequisites.0.title", "署名する")
        .equals("available_prerequisites.0.title", "書類を印刷する");

    app.delete(format!("{prerequisites}/{}", print.id))
        .acting_as(&owner)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn prerequisites_reject_self_duplicates_cycles_and_foreign_tasks(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let a = task(&owner, "A").await?;
    let b = task(&owner, "B").await?;
    let c = task(&owner, "C").await?;
    let foreign = task(&other, "他人のタスク").await?;
    let post = |task: &Task, prerequisite: &Task| {
        app.post(format!("/tasks/{}/prerequisites", task.id))
            .acting_as(&owner)
            .form([("prerequisite_id", prerequisite.id.to_string())])
    };

    post(&a, &a).await.assert_invalid(&["prerequisite_id"]);

    post(&a, &b).await.assert_redirect_to(format!("/tasks/{}/edit", a.id));
    post(&a, &b).await.assert_invalid(&["prerequisite_id"]);

    post(&b, &a).await.assert_invalid(&["prerequisite_id"]);
    post(&b, &c).await.assert_redirect_to(format!("/tasks/{}/edit", b.id));
    post(&c, &a).await.assert_invalid(&["prerequisite_id"]);

    post(&a, &foreign).await.assert_invalid(&["prerequisite_id"]);
    app.post(format!("/tasks/{}/prerequisites", foreign.id))
        .acting_as(&owner)
        .form([("prerequisite_id", a.id.to_string())])
        .await
        .assert_not_found();
    app.post(format!("/tasks/{}/prerequisites", a.id))
        .acting_as(&owner)
        .form([("prerequisite_id", "999999")])
        .await
        .assert_invalid(&["prerequisite_id"]);

    app.get(format!("/tasks/{}/edit", a.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("prerequisites.0.title", "B")
        .equals("available_prerequisites.0.title", "C");
    app.get(format!("/tasks/{}/edit", c.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("available_prerequisites", json!([]));

    app.delete(format!("/tasks/{}/prerequisites/{}", a.id, b.id))
        .acting_as(&other)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn items_are_shared_across_tasks_and_prepared_per_task(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let print = task(&owner, "書類を印刷する").await?;
    let mail = task(&owner, "書類を郵送する").await?;
    let paper = item(&owner, "A4用紙").await?;
    let envelope = item(&owner, "封筒").await?;
    let print_edit = format!("/tasks/{}/edit", print.id);
    let mail_edit = format!("/tasks/{}/edit", mail.id);

    for (task, item) in [(&print, &paper), (&print, &envelope), (&mail, &paper)] {
        app.post(format!("/tasks/{}/items", task.id))
            .acting_as(&owner)
            .form([("item_id", item.id.to_string())])
            .await
            .assert_redirect_to(format!("/tasks/{}/edit", task.id));
    }
    app.get(&print_edit)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("required_items.0.name", "A4用紙")
        .equals("required_items.0.prepared", false)
        .equals("required_items.1.name", "封筒")
        .equals("available_items", json!([]));

    let prepare = format!("/tasks/{}/items/{}/preparation", print.id, paper.id);
    app.put(&prepare)
        .acting_as(&owner)
        .await
        .assert_redirect_to(&print_edit);
    app.get(&print_edit)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("required_items.0.prepared", true)
        .equals("required_items.1.prepared", false);
    app.get(&mail_edit)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("required_items.0.name", "A4用紙")
        .equals("required_items.0.prepared", false);

    app.delete(&prepare)
        .acting_as(&owner)
        .await
        .assert_redirect_to(&print_edit);
    app.get(&print_edit)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("required_items.0.prepared", false);

    app.delete(format!("/tasks/{}/items/{}", print.id, paper.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to(&print_edit);
    app.get(&print_edit)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("required_items.0.name", "封筒")
        .equals("available_items.0.name", "A4用紙");
    app.get(&mail_edit)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("required_items.0.name", "A4用紙");

    app.delete(format!("/tasks/{}/items/{}", print.id, paper.id))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.put(format!("/tasks/{}/items/{}/preparation", print.id, paper.id))
        .acting_as(&owner)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn items_reject_duplicates_and_foreign_records(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let mine = task(&owner, "自分のタスク").await?;
    let foreign_task = task(&other, "他人のタスク").await?;
    let paper = item(&owner, "A4用紙").await?;
    let foreign_item = item(&other, "他人のアイテム").await?;
    let items = format!("/tasks/{}/items", mine.id);

    app.post(&items)
        .acting_as(&owner)
        .form([("item_id", paper.id.to_string())])
        .await
        .assert_redirect_to(format!("/tasks/{}/edit", mine.id));
    app.post(&items)
        .acting_as(&owner)
        .form([("item_id", paper.id.to_string())])
        .await
        .assert_invalid(&["item_id"]);
    app.post(&items)
        .acting_as(&owner)
        .form([("item_id", foreign_item.id.to_string())])
        .await
        .assert_invalid(&["item_id"]);

    let foreign_items = format!("/tasks/{}/items", foreign_task.id);
    app.post(&foreign_items)
        .acting_as(&owner)
        .form([("item_id", paper.id.to_string())])
        .await
        .assert_not_found();
    app.put(format!("/tasks/{}/items/{}/preparation", mine.id, paper.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.delete(format!("{items}/{}", paper.id))
        .acting_as(&other)
        .await
        .assert_not_found();

    app.get(format!("/tasks/{}/edit", mine.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("required_items.0.name", "A4用紙")
        .equals("required_items.0.prepared", false);

    Ok(())
}

#[laravel::test]
async fn concurrent_opposite_prerequisites_cannot_form_a_cycle(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let first = task(&owner, "一つ目").await?;
    let second = task(&owner, "二つ目").await?;

    let (forward, backward) = tokio::join!(
        app.post(format!("/tasks/{}/prerequisites", first.id))
            .acting_as(&owner)
            .header("Accept", "application/json")
            .form([("prerequisite_id", second.id.to_string())]),
        app.post(format!("/tasks/{}/prerequisites", second.id))
            .acting_as(&owner)
            .header("Accept", "application/json")
            .form([("prerequisite_id", first.id.to_string())]),
    );

    let rejected = [&forward, &backward]
        .into_iter()
        .filter(|response| response.status() == 422)
        .count();
    assert_eq!(rejected, 1);
    Ok(())
}

#[laravel::test]
async fn concurrent_duplicate_prerequisites_are_rejected_with_422(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let apply = task(&owner, "申請する").await?;
    let print = task(&owner, "書類を印刷する").await?;
    let url = format!("/tasks/{}/prerequisites", apply.id);

    let (first, second) = tokio::join!(
        app.post(&url)
            .acting_as(&owner)
            .header("Accept", "application/json")
            .form([("prerequisite_id", print.id.to_string())]),
        app.post(&url)
            .acting_as(&owner)
            .header("Accept", "application/json")
            .form([("prerequisite_id", print.id.to_string())]),
    );

    let rejected = [&first, &second]
        .into_iter()
        .filter(|response| response.status() == 422)
        .count();
    assert_eq!(rejected, 1);
    Ok(())
}
