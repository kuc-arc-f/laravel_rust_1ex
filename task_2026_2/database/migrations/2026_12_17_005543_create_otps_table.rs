use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("otps", |table| {
            table.id();
            table.big_integer("user_id");
            table.text("code_hash");
            table.big_integer("expires_at");
            table.big_integer("attempts").default(0);
            table.big_integer("created_at_num").default(0);
            table.timestamps();
        })
        .await;
        
    tx.schema()
        .create("mail_sessions", |table| {
            table.text("token_hash").primary();
            table.big_integer("user_id");
            table.big_integer("expires_at");
            table.timestamps();
        })
        .await           
}
