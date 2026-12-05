use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spec_decisions", |table| {
            table.id();
            table.foreign_id("spec_product_id").constrained().cascade_on_delete();
            table.string("anchor");
            table.string("verdict").length(16);
            table.string("reason").length(16).nullable();
            table.text("note").nullable();
            table.text("answer").nullable();
            table.timestamp("answered_at").nullable();
            table.timestamps();

            table.unique(["spec_product_id", "anchor"]);
        })
        .await
}
