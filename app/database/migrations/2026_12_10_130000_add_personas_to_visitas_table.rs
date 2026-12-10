use laravel::db::Transaction;

/// Cuántas personas hay en la vivienda; vacío cuando la visita dice que no hay personas.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("visitas", |table| {
            table.integer("personas").nullable();
        })
        .await
}
