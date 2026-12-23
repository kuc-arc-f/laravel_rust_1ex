use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("task_item", |table| {
            table.id();
            table.big_integer("project_id").default(0);
            table.big_integer("user_id").default(0);
            table.text("title");
            table.text("content").nullable();
            table.big_integer("complete");
            table.big_integer("start_date");
            table.text("status");
            table.timestamps();
        })
        .await
}
