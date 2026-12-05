use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("item_images", |table| {
            table.id();
            table.foreign_id("item_id").constrained().cascade_on_delete();
            table.string("content_type").length(100);
            table.binary("data");
            table.timestamps();
            table.unique(["item_id"]);
        })
        .await
}
