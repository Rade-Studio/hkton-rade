use laravel::db::Transaction;

/// Biblioteca de explicaciones para «Mi vivienda» (reto 2, sección 6; ia-biblioteca S10).
/// `clave` es la combinación `amenaza|nivel|medida`; `version`, la versión de datos (regla 8).
/// `contenido` guarda el texto con marcadores y de dónde salió. Estados: `borrador`, `aprobada`
/// y `retirada`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("explicaciones", |table| {
            table.id();
            table.integer("version");
            table.string("clave");
            table.string("estado");
            table.json("contenido");
            table.string("modelo").nullable();
            table.string("origen").nullable();
            table.integer("ms");
            table.foreign_id("aprobada_por").nullable().references("users").null_on_delete();
            table.timestamp("aprobada_en").nullable();
            table.timestamps();

            table.index(["version", "clave", "estado"]);
        })
        .await
}
