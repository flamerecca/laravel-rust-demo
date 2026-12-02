use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customers", |table| {
            table.id();
            table.string("name").index();
            table.text("email");
            table.text("phone");
            table.timestamps();
        })
        .await
}
