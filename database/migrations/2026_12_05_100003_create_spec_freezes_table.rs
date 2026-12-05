use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spec_freezes", |table| {
            table.id();
            table.foreign_id("spec_product_id").constrained().cascade_on_delete();
            table.string("release").length(32);
            table.json("tags");
            table.timestamps();
        })
        .await
}
