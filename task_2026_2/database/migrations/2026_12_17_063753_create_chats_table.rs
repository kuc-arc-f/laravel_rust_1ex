use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chats", |table| {
            table.id();
            table.text("name");
            table.text("content").nullable();
            table.timestamps();
        })
        .await
}
