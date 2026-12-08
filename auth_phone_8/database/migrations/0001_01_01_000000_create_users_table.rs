use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.text("password_hash");
            table.big_integer("email_verified").default(0);
            table.text("totp_secret").default("");
            table.big_integer("totp_enabled").default(0);
            table.big_integer("email_verified_at").default(0);
            table.big_integer("last_totp_step").default(0);
            table.remember_token();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
