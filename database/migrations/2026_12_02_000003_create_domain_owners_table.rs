use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("domain_owners", |table| {
            table.id();
            table.string("name");
            table.string("email");
            table.string("company").nullable();
            table.timestamps();
        })
        .await
}
