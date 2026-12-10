use laravel::db::Transaction;

/// Acta de la decisión (reto 2, sección 6). Cada redacción agrega una fila; manda la última.
/// `contenido` guarda el documento ya armado (secciones, Markdown y hechos) y de dónde salió su prosa.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("actas", |table| {
            table.id();
            table.foreign_id("decision_id").references("decisiones");
            table.json("contenido");
            table.string("modelo").nullable();
            table.string("origen").nullable();
            table.integer("ms");
            table.foreign_id("creado_por").nullable().references("users").null_on_delete();
            table.timestamps();

            table.index(["decision_id"]);
        })
        .await
}
