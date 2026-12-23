use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chat_post", |table| {
            table.id();
            table.big_integer("chat_id");
            table.big_integer("user_id");
            table.text("title").nullable();
            table.text("body").nullable();
            table.timestamps();
        })
        .await
}
