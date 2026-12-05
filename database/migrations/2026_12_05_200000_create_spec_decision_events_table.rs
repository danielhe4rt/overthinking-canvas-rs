use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spec_decision_events", |table| {
            table.id();
            table.foreign_id("spec_product_id").constrained().cascade_on_delete();
            table.string("anchor");
            table.string("kind").length(16);
            table.string("verdict").length(16).nullable();
            table.string("reason").length(16).nullable();
            table.text("note").nullable();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.timestamps();

            table.index(["spec_product_id", "created_at"]);
        })
        .await?;

    laravel::db::query!(
        "INSERT INTO spec_decision_events (spec_product_id, anchor, kind, verdict, reason, note, created_at, updated_at)
         SELECT spec_product_id, anchor, 'decided', verdict, reason, note, updated_at, updated_at FROM spec_decisions"
    )
    .statement()
    .await?;

    Ok(())
}
