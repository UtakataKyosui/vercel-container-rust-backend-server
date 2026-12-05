use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("items", |table| {
            table.drop_column("image_path");
            table.big_integer("image_version").nullable();
        })
        .await
}
