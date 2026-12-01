use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("canvas_versions", |table| {
            table.id();
            table.foreign_id("canvas_id").constrained().cascade_on_delete();
            table.integer("number");
            table.json("document");
            table.json("transcript").nullable();
            table.json("warnings");
            table.json("changes");
            table.text("note").nullable();
            table.string("author").length(16);
            table.timestamps();

            table.unique(["canvas_id", "number"]);
        })
        .await
}
