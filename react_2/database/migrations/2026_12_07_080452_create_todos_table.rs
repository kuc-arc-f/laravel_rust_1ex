use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("todos", |table| {
            table.id();
            table.text("title");
            table.text("content").nullable();
            table.timestamps();
        })
        .await
}
