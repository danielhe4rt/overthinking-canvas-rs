use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("images", |table| {
            table.foreign_id("team_id").nullable().constrained().cascade_on_delete();
            table.drop_unique("images_sha256_unique");
            table.unique(["team_id", "sha256"]);
        })
        .await
}
