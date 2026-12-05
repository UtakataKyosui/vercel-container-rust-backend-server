use app::models::{Item, Task, TaskItem, TaskPrerequisite, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn database_rejects_self_references_and_duplicate_links(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let a = create!(Task {
        user_id: user.id,
        title: "A".to_string()
    })
    .await?;
    let b = create!(Task {
        user_id: user.id,
        title: "B".to_string()
    })
    .await?;
    let paper = create!(Item {
        user_id: user.id,
        name: "A4用紙".to_string()
    })
    .await?;

    assert!(
        create!(TaskPrerequisite {
            task_id: a.id,
            prerequisite_id: a.id
        })
        .await
        .is_err()
    );
    create!(TaskPrerequisite {
        task_id: a.id,
        prerequisite_id: b.id
    })
    .await?;
    assert!(
        create!(TaskPrerequisite {
            task_id: a.id,
            prerequisite_id: b.id
        })
        .await
        .is_err()
    );

    create!(TaskItem {
        task_id: a.id,
        item_id: paper.id
    })
    .await?;
    assert!(
        create!(TaskItem {
            task_id: a.id,
            item_id: paper.id
        })
        .await
        .is_err()
    );
    create!(TaskItem {
        task_id: b.id,
        item_id: paper.id
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn tasks_report_incomplete_prerequisites_and_unprepared_items(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut done = create!(Task {
        user_id: user.id,
        title: "完了済み".to_string()
    })
    .await?;
    let open = create!(Task {
        user_id: user.id,
        title: "未完了".to_string()
    })
    .await?;
    let target = create!(Task {
        user_id: user.id,
        title: "対象".to_string()
    })
    .await?;
    let paper = create!(Item {
        user_id: user.id,
        name: "A4用紙".to_string()
    })
    .await?;
    let envelope = create!(Item {
        user_id: user.id,
        name: "封筒".to_string()
    })
    .await?;
    update!(done { completed: true }).await?;

    for prerequisite in [&done, &open] {
        create!(TaskPrerequisite {
            task_id: target.id,
            prerequisite_id: prerequisite.id
        })
        .await?;
    }
    for item in [&paper, &envelope] {
        create!(TaskItem {
            task_id: target.id,
            item_id: item.id
        })
        .await?;
    }
    update!(TaskItem::query().filter(TaskItem::task_id.eq(target.id) & TaskItem::item_id.eq(paper.id)) {
        prepared: true,
    })
    .await?;

    let incomplete: Vec<_> = target
        .incomplete_prerequisites()
        .await?
        .into_iter()
        .map(|t| t.title)
        .collect();
    assert_eq!(incomplete, ["未完了"]);
    let unprepared: Vec<_> = target.unprepared_items().await?.into_iter().map(|i| i.name).collect();
    assert_eq!(unprepared, ["封筒"]);
    assert_eq!(target.required_items().await?.len(), 2);
    assert!(open.incomplete_prerequisites().await?.is_empty());

    Ok(())
}
