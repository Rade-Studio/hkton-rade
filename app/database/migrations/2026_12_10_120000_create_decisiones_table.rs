use laravel::db::Transaction;

/// Decisión del plan: el presupuesto aprobado, una intervención por zona financiada y la cronología
/// de cada intervención. `version` es la versión de datos activa al aprobar (`versiones_datos.v`).
/// Montos y costos en miles de pesos.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("decisiones", |table| {
            table.id();
            table.integer("version");
            table.string("criterio");
            table.integer("monto");
            table.integer("gasto");
            table.integer("criticos_antes");
            table.integer("criticos_despues");
            table.integer("personas");
            table.integer("menores_5");
            table.integer("adultos_mayores");
            table.integer("discapacidad");
            table.text("nota").nullable();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("intervenciones", |table| {
            table.id();
            table.foreign_id("decision_id").references("decisiones");
            table.string("zona");
            table.string("medida");
            table.integer("costo");
            table.string("estado");
            table.timestamps();

            table.index(["zona"]);
        })
        .await?;

    tx.schema()
        .create("intervencion_eventos", |table| {
            table.id();
            table.foreign_id("intervencion_id").references("intervenciones");
            table.string("de").nullable();
            table.string("a");
            table.text("nota").nullable();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.timestamp("created_at");
        })
        .await
}
