# `crates/clima`: condición de hoy y escenarios con Open-Meteo y NASA POWER

Capa aparte del modelo de riesgo: **no cambia el puntaje ni el plan**. Dice cómo está hoy el terreno y qué pasaría con un clima dado.

| Módulo | Qué hace |
|---|---|
| `fuentes` | Catálogo de fuentes en palabras simples: qué aporta cada una, dónde se usa, licencia y cita. Indica qué fuentes están encendidas |
| `lectura` | Arma las URL y lee las respuestas JSON de Open-Meteo y NASA POWER. No usa red |
| `condicion` | Reglas de **ladera saturada** e **incendio**, con un motivo por dato (su fuente y su fecha) y los próximos días |
| `escenario` | Simulador «¿qué pasaría si?»: la misma regla con entrada Estaciones propias, Historial guardado, Pronóstico 72 h (`SerieApi`, hora a hora) o Manual; inmuebles, personas y hogares con consentimiento por zona |

La biblioteca no consulta la red: la app le pasa las respuestas. Solo el CLI, con la función `red` (activa por defecto), llama a las APIs.

```bash
cargo run --release --manifest-path crates/clima/Cargo.toml                    # escribe salidas/condicion.json y salidas/crudo/*.json
cargo run --release --manifest-path crates/clima/Cargo.toml -- --sin-nasa      # o --sin-open-meteo
cargo run --release --manifest-path crates/clima/Cargo.toml -- escenario archivo --hora "2026-09-20 13:00"
cargo run --release --manifest-path crates/clima/Cargo.toml -- escenario manual --zona ZD-01 --lluvia-24h 60
cargo run --release --manifest-path crates/clima/Cargo.toml -- escenario api
cargo test --manifest-path crates/clima/Cargo.toml
```

- **Crudos:** si una fuente está apagada o su consulta falla, `salidas/crudo/<fuente>.json` queda como `{"estado": "apagada" | "error: …"}`, sin la respuesta anterior. De NASA POWER se usa lo que llegó (serie diaria o climatología). `escenario api` termina con error si la última consulta no trajo datos de Open-Meteo.

- **Cómo conectarlo en la app:** `docs/integracion-clima.md`.
- **Reglas, umbrales y límites de cada fuente:** la misma guía y `src/condicion.rs` (`Parametros`).
