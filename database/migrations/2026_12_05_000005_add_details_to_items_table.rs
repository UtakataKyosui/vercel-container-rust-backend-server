use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("items", |table| {
            table.text("description").nullable();
            table.string("category").length(100).nullable();
            table.string("image_path").nullable();
            table.integer("stock").default(0);
            table.index(["user_id", "category"]);
        })
        .await
}
