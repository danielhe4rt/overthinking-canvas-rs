use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spec_checks", |table| {
            table.id();
            table.foreign_id("spec_product_id").constrained().cascade_on_delete();
            table.string("repo");
            table.string("commit");
            table.string("stack").nullable();
            table.json("document");
            table.json("coverage");
            table.json("warnings");
            table.timestamps();

            table.index(["spec_product_id", "repo"]);
        })
        .await
}
