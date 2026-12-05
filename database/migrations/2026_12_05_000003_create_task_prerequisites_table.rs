use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("task_prerequisites", |table| {
            table.id();
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.foreign_id("prerequisite_id").references("tasks").cascade_on_delete();
            table.timestamps();
            table.unique(["task_id", "prerequisite_id"]);
            table.index(["prerequisite_id"]);
            table.check(
                "task_prerequisites_not_self_check",
                col("task_id").ne(col("prerequisite_id")),
            );
        })
        .await
}
