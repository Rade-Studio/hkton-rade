use laravel::db::Transaction;

/// Boletín por zona (reto 2, sección 6). `contenido` guarda el texto con marcas, los hechos y de
/// dónde salió el texto; `version` es la versión de datos de la decisión. Estados: `borrador`,
/// `publicado` y `retirado`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("boletines", |table| {
            table.id();
            table.integer("version");
            table.foreign_id("decision_id").references("decisiones");
            table.string("zona");
            table.string("estado");
            table.json("contenido");
            table.string("modelo").nullable();
            table.string("origen").nullable();
            table.integer("ms");
            table.foreign_id("creado_por").nullable().references("users").null_on_delete();
            table.foreign_id("publicado_por").nullable().references("users").null_on_delete();
            table.timestamp("publicado_en").nullable();
            table.timestamps();

            table.index(["decision_id", "zona"]);
            table.index(["version", "estado"]);
        })
        .await
}
