use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.text("password_hash");
            table.big_integer("email_verified").default(0);
            table.timestamp("email_verified_at").nullable();
            table.remember_token();
            table.timestamps();
        })
        .await
}
