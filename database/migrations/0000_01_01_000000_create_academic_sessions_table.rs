use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("academic_sessions", |table| {
            table.id();
            table.string("name");
            table.boolean("is_default").default(false);
            table.timestamps();
        })
        .await
}
