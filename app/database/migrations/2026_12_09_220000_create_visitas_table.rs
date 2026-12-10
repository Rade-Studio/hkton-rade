use laravel::db::Transaction;

/// Visitas de campo: lo observado en la vivienda, atado a la versión de datos activa (`version` = `versiones_datos.v`).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("visitas", |table| {
            table.id();
            table.integer("version");
            table.string("id_inmueble");
            table.boolean("hay_personas");
            table.string("material");
            table.string("estado");
            table.json("senales");
            table.integer("hogares");
            table.text("observaciones").nullable();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.timestamps();

            table.index(["version", "id_inmueble"]);
        })
        .await
}
