# pruebas-paralelo: que las pruebas de la app corran en paralelo sin fallar

Rama `fix/pruebas-en-paralelo`, desde `main`. Las pruebas de `app/` comparten un solo archivo SQLite y por eso fallan a veces al correr en paralelo; el CI las corre con un hilo y tarda. Se aísla la base de cada prueba para poder correrlas en paralelo.
Pruebas: `DB_CONNECTION=sqlite cargo test` en `app/` con los hilos por defecto, cinco corridas completas seguidas sin un solo fallo; `cargo clippy --all-targets -- -D warnings`.

## Specs

- **S1** Pedido del líder (2026-12-10), al ver el CI: «por que no corriste las pruebas en el CI en paralelo? para que sea mas rapido».
- **S2** Causa. `app/src/config/database.rs` fija el archivo `storage/app/database.sqlite` para SQLite y `app/src/testing.rs` crea cada aplicación de prueba con `.refresh_database()` sobre ese mismo archivo. Con varios hilos, dos pruebas arrancan a la vez y una falla en `DatabaseServiceProvider` con «the SQLite database is locked by another connection's write, and the busy timeout passed». Con cuatro hilos ha fallado entre una y tres pruebas en casi todas las corridas completas; con un hilo pasan todas (194 pruebas, unos 400 s).
- **S3** Cada prueba usa su propia base SQLite, para que ninguna espere ni bloquee a otra. Los archivos temporales no quedan en el repositorio ni se acumulan sin límite.
- **S4** Producción y el uso local no cambian: con `DATABASE_URL` (PostgreSQL) todo sigue igual, y `DB_CONNECTION=sqlite` sin más configuración sigue usando `storage/app/database.sqlite`.
- **S5** Ninguna prueba se quita, se salta ni se debilita. Si alguna dependía de compartir la base con otra, se reporta.
- **S6** El CI (`.github/workflows/ci.yml`, que llega con el PR #68) deja de pasar `--test-threads=1` cuando esto esté en `main`. Ese cambio lo hace quien integra.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2–S5 | Base aislada por prueba en `testing.rs` y la configuración de SQLite; cinco corridas completas en paralelo sin fallos | pendiente |
| T2 | S6 | CI sin `--test-threads=1` | pendiente |

## Log

- **L1** (2026-12-10) El líder había dejado para después el arreglo del bloqueo de SQLite en las pruebas; lo retoma al pedir un CI más rápido. Los tres trabajos del CI ya corren en paralelo entre sí; lo lento es `app`, que corre sus pruebas con un hilo por este bloqueo.
- **L2** (2026-12-10) Lo que hace el framework (`laravel-rust-database-0.3.0/src/db/migrations/refresh.rs`, `refresh` y `Slot::lease`): con un archivo SQLite, cada prueba ya toma una copia numerada (`storage/app/database_N.sqlite`) marcada con un candado de archivo en `$TMPDIR/laravel-rust-test-databases/`, y la reclama con `DELETE FROM refreshed_database` dentro de una transacción que nunca confirma. El candado se suelta al soltar la aplicación, pero la conexión SQLite se cierra después y de forma asíncrona (`SqliteConn::drop` solo envía `Close` a su hilo), con su escritura aún abierta; la prueba siguiente toma esa copia y su `DELETE` espera hasta agotar el busy timeout. Con una base en memoria el framework no usa copias ni candados: migra la base de cada aplicación al arrancar (`is_in_memory`, rama sin `slot`). Cambio: `app/src/config/database.rs` usa `sqlite::memory:` para la conexión `sqlite` cuando `APP_ENV=testing` (lo pone `src/testing.rs`); fuera de pruebas sigue el archivo, y `DATABASE_URL` sigue reemplazando la conexión por defecto. Cinco corridas con hilos por defecto: 194/194, sin «database is locked», 130 s (con compilación), 95, 101, 114 y 103 s; con un hilo 381 s. Ninguna prueba dependía de compartir la base.
- **L3** (2026-12-10) T2: el CI deja de pasar `--test-threads=1`. La comprobación de S4 la hace quien integra con la imagen real: la app con `DATABASE_URL` de PostgreSQL arranca y migra igual que antes.
