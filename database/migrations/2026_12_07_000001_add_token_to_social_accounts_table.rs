use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("social_accounts", |table| {
            table.text("token").nullable();
        })
        .await
}
