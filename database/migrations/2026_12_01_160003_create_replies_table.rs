use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("replies", |table| {
            table.id();
            table.foreign_id("question_id").constrained().cascade_on_delete();
            table.string("author").length(16);
            table.text("body");
            table.integer("version_number").nullable();
            table.timestamps();
        })
        .await
}
