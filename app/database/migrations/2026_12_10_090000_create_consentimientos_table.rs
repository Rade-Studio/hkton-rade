use laravel::db::Transaction;

/// Aceptaciones de la política de datos (Ley 1581): qué se aceptó, qué versión y cuándo. Sin la IP completa.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("consentimientos", |table| {
            table.id();
            table.string("finalidad").index();
            table.string("version_politica");
            table.timestamp("aceptado_en");
            table.string("marcador").nullable();
        })
        .await
}
