use laravel::db::Transaction;

/// Inscripciones a los avisos por SMS. El SMS real sigue yendo solo a los celulares de prueba.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("inscripciones", |table| {
            table.id();
            table.string("celular").index();
            table.string("zona").nullable();
            table.string("barrio").nullable();
            table.foreign_id("consentimiento_id").constrained();
            table.timestamp("creado_en");
            table.timestamp("revocado_en").nullable();
        })
        .await
}
