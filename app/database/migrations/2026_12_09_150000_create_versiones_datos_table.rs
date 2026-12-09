use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("versiones_datos", |table| {
            table.id();
            table.integer("v").unique();
            table.string("origen");
            table.integer("viviendas");
            table.integer("criticas");
            table.boolean("activa").default(false);
            table.string("carpeta");
            table.timestamps();
        })
        .await
}
