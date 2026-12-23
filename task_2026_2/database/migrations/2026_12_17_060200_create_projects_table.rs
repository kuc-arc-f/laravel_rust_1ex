use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.text("name");
            table.big_integer("user_id").default(0);
            table.timestamps();
        })
        .await
}
