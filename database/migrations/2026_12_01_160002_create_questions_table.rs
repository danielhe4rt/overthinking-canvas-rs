use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("questions", |table| {
            table.id();
            table.foreign_id("canvas_id").constrained().cascade_on_delete();
            table.integer("version_number");
            table.text("anchor");
            table.string("frame_id");
            table.string("label");
            table.json("item");
            table.text("body");
            table.string("status").length(16).default("open");
            table.timestamps();

            table.index(["canvas_id", "status"]);
        })
        .await
}
