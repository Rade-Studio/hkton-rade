use laravel::db::Transaction;

/// Segunda opinión con IA (S7, S13). Las dos tablas solo se agregan: el interruptor vale lo que
/// diga su última fila (sin filas, apagado) y cada opinión queda con la versión de datos en uso.
/// Montos en miles de pesos.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ia_interruptor", |table| {
            table.id();
            table.boolean("encendida");
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.timestamp("created_at");
        })
        .await?;

    tx.schema()
        .create("segundas_opiniones", |table| {
            table.id();
            table.integer("version");
            table.string("criterio");
            table.integer("monto");
            table.json("contenido");
            table.string("modelo");
            table.string("origen");
            table.integer("ms");
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.timestamp("created_at");

            table.index(["version"]);
        })
        .await
}
