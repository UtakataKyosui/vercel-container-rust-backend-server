use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("task_items", |table| {
            table.integer("quantity").default(1);
        })
        .await
}
