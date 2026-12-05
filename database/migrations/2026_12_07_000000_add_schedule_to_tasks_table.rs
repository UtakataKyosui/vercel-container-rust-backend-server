use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            table.timestamp("starts_at").nullable();
            table.timestamp("ends_at").nullable();
            table.string("google_event_id").nullable();
        })
        .await
}
