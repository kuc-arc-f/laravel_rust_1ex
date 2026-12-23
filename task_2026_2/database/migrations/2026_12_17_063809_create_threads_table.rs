use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("threads", |table| {
            table.id();
            table.timestamps();
            table.big_integer("user_id");
            table.big_integer("chat_id");
            table.big_integer("chat_post_id");
            table.text("title").nullable();
            table.text("body").nullable();
        })
        .await
}
