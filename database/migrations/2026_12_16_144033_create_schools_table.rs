use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("schools", |table| {
            table.id();
            table.string("name");
            table.string("course_prefix").unique();
            table.timestamps();
        })
        .await
}
