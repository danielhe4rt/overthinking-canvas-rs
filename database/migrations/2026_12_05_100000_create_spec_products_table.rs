use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spec_products", |table| {
            table.id();
            table.foreign_id("team_id").constrained().cascade_on_delete();
            table.string("slug");
            table.string("name");
            table.timestamps();

            table.unique(["team_id", "slug"]);
        })
        .await
}
