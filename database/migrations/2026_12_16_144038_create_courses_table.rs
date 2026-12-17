use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("courses", |table| {
            table.id();
            table.string("title");
            table.string("code");
            table.foreign_id("academic_session_id").constrained();
            table.timestamps();

            table.unique(["academic_session_id", "code"]);
        })
        .await
}
