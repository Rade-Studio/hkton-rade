use laravel::db::Transaction;

/// Reportes de riesgo de la ciudadanía. El contacto es opcional y solo lo ven Planeación y Campo.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reportes", |table| {
            table.id();
            table.string("numero").index();
            table.string("tipo");
            table.string("zona").nullable().index();
            table.string("barrio").nullable();
            table.string("referencia").nullable();
            table.text("descripcion").nullable();
            table.string("contacto").nullable();
            table.foreign_id("consentimiento_id").constrained();
            table.string("estado");
            table.timestamp("creado_en");
        })
        .await
}
