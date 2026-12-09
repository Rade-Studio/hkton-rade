use laravel::db::Transaction;

/// Avisos por SMS: solo conteos y el texto enviado, nunca teléfonos ni datos de los hogares (Ley 1581).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("avisos", |table| {
            table.id();
            table.string("zona").index();
            table.string("nivel");
            table.string("origen");
            table.text("motivo").nullable();
            table.string("texto");
            table.integer("hogares");
            table.integer("destinatarios");
            table.string("estado");
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("aviso_envios", |table| {
            table.id();
            table.foreign_id("aviso_id").constrained().cascade_on_delete();
            table.string("destino");
            table.string("estado");
            table.string("telnyx_id").nullable().index();
            table.text("error").nullable();
            table.timestamps();
        })
        .await
}
