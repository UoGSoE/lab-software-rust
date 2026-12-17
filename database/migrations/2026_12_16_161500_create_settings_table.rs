use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.date("requests_open_on").nullable();
            table.date("requests_close_on").nullable();
            table.integer("reminder_days").default(7);
            table.timestamps();
        })
        .await
}
