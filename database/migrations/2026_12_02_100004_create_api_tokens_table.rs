use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("api_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("team_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("token_hash").length(64).unique();
            table.string("last_four").length(4);
            table.timestamp("last_used_at").nullable();
            table.timestamps();

            table.index(["user_id", "team_id"]);
        })
        .await
}
