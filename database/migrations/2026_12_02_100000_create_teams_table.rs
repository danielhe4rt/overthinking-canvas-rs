use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("teams", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.boolean("personal").default(false);
            table.foreign_id("owner_id").references("users").cascade_on_delete();
            table.text("waifuvault_bucket").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("team_members", |table| {
            table.id();
            table.foreign_id("team_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("role").length(16);
            table.timestamps();

            table.unique(["team_id", "user_id"]);
            table.index("user_id");
        })
        .await
}
