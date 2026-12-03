use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("canvases", |table| {
            table.string("thumb_dark_path").nullable();
        })
        .await
}
