use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

// Producción (Coolify) usa PostgreSQL: DB_CONNECTION=postgres (el valor por defecto) y
// DATABASE_URL=postgres://... En local y en pruebas, DB_CONNECTION=sqlite usa este archivo.
#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "sqlite",
            ConnectionConfig::new("sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal"),
        )
        .apply_env(env);

    database
}
