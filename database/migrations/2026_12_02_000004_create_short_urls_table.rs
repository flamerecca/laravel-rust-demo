use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("short_urls", |table| {
            table.id();
            table.foreign_id("domain_owner_id").nullable().references("domain_owners").null_on_delete();
            table.text("original_url");
            table.string("slug").unique();
            table.boolean("is_active").default(true);
            table.date("started_at");
            table.date("ended_at");
            table.timestamps();
        })
        .await
}
