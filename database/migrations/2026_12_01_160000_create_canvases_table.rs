use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("canvases", |table| {
            table.id();
            table.string("slug").unique();
            table.string("title");
            table.text("summary");
            table.string("date").length(10);
            table.string("kind").nullable();
            table.string("project").nullable();
            table.json("tags");
            table.json("people");
            table.integer("frame_count");
            table.integer("action_count");
            table.boolean("has_transcript");
            table.integer("current_version");
            table.string("thumb_path").nullable();
            table.timestamps();

            table.index(["date", "updated_at"]);
        })
        .await
}
