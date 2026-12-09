# Conectar Open-Meteo y NASA POWER en la app (guía para dev1)

El cálculo ya existe en `crates/clima` y está probado (23 pruebas). La app solo tiene que:

1. consultar las APIs a la hora indicada;
2. guardar cada respuesta con su URL y su hora (procedencia);
3. pasarle las respuestas al crate;
4. exponer el resultado por la API.

Nunca reimplementes las reglas en la app: las mismas funciones sirven a la condición de hoy y al simulador.

```
            cada hora                     cada día
   ┌─ Open-Meteo (1 llamada, 14 zonas) ─┐  ┌─ NASA POWER (diario + climatología) ─┐
   └───────────────┬────────────────────┘  └───────────────┬─────────────────────┘
                   ▼                                       ▼
      lecturas_crudas (fuente, url, consultado_en, cuerpo JSON)   ← «¿de dónde sale?»
                   │
                   ▼  clima::leer_open_meteo / leer_nasa_diario / leer_nasa_climatologia
          clima::evaluar(...)  →  condición de hoy por zona
          clima::escenario::SerieApi::desde(...)  →  serie por hora por zona («Historial guardado» y «Pronóstico 72 h»)
                   │
                   ▼
   GET /api/condicion · GET /api/fuentes · PATCH /api/fuentes/{id} · POST /api/escenarios
```

## 1. Dependencia

En `app/Cargo.toml`, sin la función `red`, porque la app consulta con su propio cliente HTTP:

```toml
clima = { path = "../crates/clima", default-features = false }
```

## 2. Tablas

| Tabla | Columnas | Para qué |
|---|---|---|
| `fuentes` | `id` (`open_meteo`, `nasa_power`), `encendida` (bool), `ultima_consulta`, `estado` (`ok`, `apagada` o el texto del error) | Interruptores de la pantalla «Fuentes de datos». El sample no va: siempre está encendido |
| `lecturas_crudas` | `fuente`, `url`, `consultado_en`, `cuerpo` (JSON) | Procedencia: qué respondió cada API y cuándo |
| `condicion` | `generado_en`, `cuerpo` (JSON de `clima::Condicion`) | Último cálculo, para no recalcular en cada visita |

Migraciones y modelos: skill `database-and-models` (`app/.agents/skills/`).

## 3. Tareas programadas

Según `docs/scheduling.md` del crate `laravel-rust` (en `~/.cargo/registry/src/*/laravel-rust-0.3.0/docs/`), el horario se declara en `src/console/mod.rs`:

```rust
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(consultar_open_meteo).hourly();
    schedule.call(consultar_nasa_power).daily();
}
```

Cada tarea hace lo siguiente:

1. Si la fuente está apagada en `fuentes`, no consulta nada.
2. Arma la URL con el crate:
   - `clima::lectura::url_open_meteo(&clima::puntos(&datos))`, una sola llamada para las 14 zonas;
   - `url_nasa_diario(lat, lon, inicio, fin)` con los últimos 45 días y `url_nasa_climatologia(lat, lon)`, usando `clima::centro(&puntos)`.
3. Consulta con `laravel::http::client::get(url)` (ver `docs/http-client.md`) y envía la cabecera `User-Agent: territorio-previene`.
4. Guarda la respuesta en `lecturas_crudas` y actualiza `fuentes.ultima_consulta` y `fuentes.estado`. Si la llamada falla, el estado guarda el error y se conserva el último dato bueno.
5. Recalcula y guarda en `condicion`:
   ```rust
   let enc = clima::Encendidas { open_meteo, nasa_power };
   let zonas = clima::evaluar(&puntos, om.as_deref(), nasa.as_ref().map(|(d, c)| (d, c)), enc, &params);
   ```
   `params` es `clima::Parametros::default().con_eventos(&datos)`. El CLI (`crates/clima/src/main.rs`) hace exactamente esto: úsalo como referencia.

## 4. Endpoints

| Método y ruta | Rol | Devuelve |
|---|---|---|
| `GET /api/condicion` | planeación | `zonas` y `fuentes` del último cálculo |
| `GET /api/fuentes` | planeación | catálogo (`clima::catalogo`) con su estado |
| `PATCH /api/fuentes/{id}` `{"encendida": false}` | planeación | la fuente actualizada; recalcula la condición con lo que queda encendido |
| `POST /api/escenarios` | planeación | `clima::escenario::simular(...)` por zona |

Cuerpo de `POST /api/escenarios`:

```jsonc
{ "entrada": "estaciones", "hora": "2026-09-20 13:00" } // «Estaciones propias»: lluvia cargada en Cargar datos (clima_archivo)
{ "entrada": "historial", "hora": "2026-12-01T08:00" }   // «Historial guardado»: hora anterior a `ahora` de serie_api
{ "entrada": "pronostico", "hora": "2026-12-10T15:00" }  // «Pronóstico 72 h»: de `ahora` a `ahora + 72`; 409 si Open-Meteo está apagada
{ "entrada": "manual", "zona": "ZD-01",                  // zona opcional: sin ella, todas
  "clima": { "lluvia_1h": 0, "lluvia_24h": 60, "lluvia_72h_pasada": 0, "suelo": null,
             "tmax": null, "hr_min": null, "viento": null, "dias_secos": 0, "mes_seco": null } }
```

- **Serie por hora:** `condicion.json` trae `serie_api` (`horas`, `ahora` = índice de la hora actual, `dias`, `mes_seco` y por zona `lluvia`, `suelo` por hora y `lluvia_dia`, `tmax`, `hr_min`, `viento` por día). `SerieApi::clima(zona, t, parametros)` arma el clima de la hora `t` con las mismas ventanas que las estaciones: lluvia de la hora, de las 24 h que terminan en `t` y de las 72 h anteriores; suelo de la hora; temperatura, humedad y viento del día; días secos hasta ese día. `entrada_api` (resumen de hoy) se mantiene para `clima escenario api`.
- **Validación:** el `clima` de la entrada manual es un struct tipado (`Valid<T>`; skill `validation-and-input`). Rechaza valores negativos y una humedad del suelo mayor que 1.
- **Privacidad:** el resultado trae solo conteos por zona (inmuebles, personas, hogares con consentimiento), nunca hogares individuales. La lista de destinatarios se arma aparte y solo con `acepta_notificaciones = True`.

## 5. Probar sin la app

```bash
cargo run --release --manifest-path crates/clima/Cargo.toml                         # consulta real → salidas/condicion.json
cargo run --release --manifest-path crates/clima/Cargo.toml -- --sin-open-meteo      # interruptor apagado
cargo run --release --manifest-path crates/clima/Cargo.toml -- escenario archivo --hora "2026-09-20 13:00"
cargo run --release --manifest-path crates/clima/Cargo.toml -- escenario manual --zona ZD-01 --lluvia-24h 60
cargo test --manifest-path crates/clima/Cargo.toml
```

## Reglas (resumen para explicar)

- **Ladera saturada:**
  - Alerta si se esperan 45 mm o más en 24 h. Es la menor lluvia con la que hubo un deslizamiento en `eventos_historicos.csv`, y se calcula, no se escribe a mano.
  - También alerta si el suelo está saturado (40 % o más) y llovieron 20 mm o más en 3 días.
  - Atención desde 25 mm esperados, 40 mm en 3 días o suelo saturado con 10 mm de lluvia.
  - El suelo húmedo sin lluvia no sube el nivel, porque en suelos arcillosos es normal.
- **Incendio:** cuenta 5 condiciones y el nivel depende de cuántas se cumplen (0–1 Bajo, 2 Moderado, 3 Alto, 4–5 Muy alto):
  1. temperatura de 33 °C o más;
  2. humedad del aire de 45 % o menos;
  3. viento de 20 km/h o más;
  4. 10 días o más sin lluvia;
  5. mes más seco que la mitad de lo normal (NASA POWER).
- **Inundación (solo en escenarios):** alerta desde el umbral de lluvia por hora de cada zona (GeoJSON); atención desde el 70 % de ese umbral.

Todos los umbrales están en `clima::Parametros`: se ajustan en un solo lugar.

## Fuentes, licencias y límites (citar en el documento de integración)

| Fuente | Cita | Licencia | Límite que hay que decir |
|---|---|---|---|
| Open-Meteo | Zippenfenig, P. (2023). Open-Meteo.com Weather API. https://open-meteo.com | CC BY 4.0. Gratis para uso no comercial; una entidad pública puede instalarlo en su servidor (código abierto) | Un dato por sector de unos 10 km: las 7 zonas de ladera e incendio caen en 3 celdas |
| NASA POWER | NASA Langley Research Center, POWER Project. https://power.larc.nasa.gov | Datos públicos; citar | Una sola celda (unos 50 km) para la ciudad; llega con 2 a 5 días de retraso |
| Open-Meteo caudal (GloFAS) | — | — | **No se usa**: no ve los arroyos urbanos (devolvió 0,02 m³/s) |
