use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("domain_tags", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("domain_tag_short_url", |table| {
            table.foreign_id("domain_tag_id").constrained().cascade_on_delete();
            table.foreign_id("short_url_id").constrained().cascade_on_delete();

            table.unique(["domain_tag_id", "short_url_id"]);
        })
        .await
}
