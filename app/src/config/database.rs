use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

// Producción (Coolify) usa PostgreSQL: DB_CONNECTION=postgres (el valor por defecto) y
// DATABASE_URL=postgres://... En local, DB_CONNECTION=sqlite usa este archivo.
// En pruebas (APP_ENV=testing, que pone src/testing.rs) cada aplicación tiene su propia base
// SQLite en memoria: si todas compartieran el archivo, una prueba podía tomar la copia que otra
// acababa de soltar mientras su conexión aún tenía la escritura abierta, y fallaba con
// «database is locked». La base en memoria se migra al arrancar y muere con la prueba.
#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);
    let sqlite = if env.get::<String>("APP_ENV").as_deref() == Some("testing") {
        "sqlite::memory:"
    } else {
        "sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal"
    };

    database
        .add_connection("sqlite", ConnectionConfig::new(sqlite))
        .apply_env(env);

    database
}
