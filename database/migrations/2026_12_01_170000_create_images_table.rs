use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("images", |table| {
            table.id();
            table.string("sha256").length(64).unique();
            table.text("url");
            table.string("token").nullable();
            table.string("filename");
            table.string("mime").length(32);
            table.integer("size");
            table.integer("width");
            table.integer("height");
            table.string("uploaded_by").length(16);
            table.timestamps();
        })
        .await
}
