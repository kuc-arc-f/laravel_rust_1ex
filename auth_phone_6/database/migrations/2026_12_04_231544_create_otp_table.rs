use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("otp_sessions", |table| {
            table.text("token").primary();
            table.big_integer("user_id");
            table.text("state");
            table.big_integer("expires_at");
            table.timestamps();
        })
        .await
}
