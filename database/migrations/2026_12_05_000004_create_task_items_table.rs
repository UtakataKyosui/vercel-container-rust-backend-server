use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("task_items", |table| {
            table.id();
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.foreign_id("item_id").constrained().cascade_on_delete();
            table.boolean("prepared").default(false);
            table.timestamps();
            table.unique(["task_id", "item_id"]);
            table.index(["item_id"]);
        })
        .await
}
