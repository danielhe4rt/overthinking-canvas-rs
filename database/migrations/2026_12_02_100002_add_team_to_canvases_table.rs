use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("canvases", |table| {
            table.foreign_id("team_id").nullable().constrained().cascade_on_delete();
            table.foreign_id("project_id").nullable().constrained().null_on_delete();
            table.drop_unique("canvases_slug_unique");
            table.unique(["team_id", "slug"]);
            table.index(["team_id", "project_id"]);
        })
        .await
}
