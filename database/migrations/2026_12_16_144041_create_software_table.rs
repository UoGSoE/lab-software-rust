use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("software", |table| {
            table.id();
            table.string("name");
            table.string("version").nullable();
            table.json("os");
            table.string("lab").nullable();
            table.text("config").nullable();
            table.text("notes").nullable();
            table.boolean("is_new").default(false);
            table.boolean("is_free").default(false);
            table.string("licence_type").nullable();
            table.text("licence_details").nullable();
            table.foreign_id("created_by").references("users");
            table.foreign_id("academic_session_id").constrained();
            table.foreign_id("course_id").nullable().constrained();
            table.foreign_id("removed_by").nullable().references("users");
            table.timestamp("removed_at").nullable();
            table.timestamps();
        })
        .await
}
