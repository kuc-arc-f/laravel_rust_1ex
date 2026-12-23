use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bookmark", |table| {
            table.id();
            table.big_integer("user_id");
            table.big_integer("chat_id");
            table.big_integer("chat_post_id");
            table.timestamps();
        })
        .await
}
