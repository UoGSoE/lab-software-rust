use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("activity_logs", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained();
            table.text("message");
            table.timestamps();
        })
        .await
}
