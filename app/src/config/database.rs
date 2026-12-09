use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

// SQLite: un solo archivo, sin servidor aparte. En Coolify vive en un volumen
// montado en storage/app. Selecciónala con DB_CONNECTION=sqlite.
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
