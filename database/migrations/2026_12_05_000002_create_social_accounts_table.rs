use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("password").nullable().change();
        })
        .await?;

    tx.schema()
        .create("social_accounts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("provider");
            table.string("provider_id");
            table.timestamps();
            table.unique(["provider", "provider_id"]);
            table.unique(["user_id", "provider"]);
        })
        .await
}
