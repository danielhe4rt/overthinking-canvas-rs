use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("canvas_exports", |table| {
            table.id();
            table.foreign_id("canvas_id").constrained().cascade_on_delete();
            table.integer("version_number");
            table.string("sha256").length(64);
            table.text("url");
            table.string("token").nullable();
            table.integer("size");
            table.timestamps();

            table.unique(["canvas_id", "version_number", "sha256"]);
        })
        .await
}
