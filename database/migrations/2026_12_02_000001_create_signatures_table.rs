use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("signatures", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.string("phone").nullable();
            table.text("comment").nullable();
            table.timestamps();
        })
        .await
}
