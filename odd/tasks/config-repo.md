# config-repo: dejar el repositorio presentable y con despliegue automático

Rama `chore/config-repo`, desde `main`. README ordenado con el equipo, CI/CD con despliegue automático a Coolify, versiones con etiqueta y release, temas del repositorio. No cambia código de la app ni del motor.
Pruebas: las mismas órdenes que corre el CI, una vez en local; y la primera corrida del flujo en GitHub. Cierre del reto: jueves 10 de diciembre, 4:30 p. m.

## Specs

- **S1** Pedido del líder (2026-12-10): «necesito configurar todo el repositorio, mencionar a los 3 integrantes que colaboraron, organizar el readme, agregar las etiquetas, crear ci/cd para autodeploys, el ultimo release y tags y las custom properties, debes agregar tambien a rockmake como colaborador ya que estuvo ayudando con todo el proceso de la idea, conceptos y diseÑo». Aclaró después: «1. buscalos en el repositorio, 2. ya los tiene, 3. temas del repositorio, 4. vamos buscando la version 0.1.x».
- **S2** Equipo en el README. Tres personas, las que participaron en la hackatón, con su usuario de GitHub y su nombre público:

  | Usuario | Nombre público | Aporte |
  |---|---|---|
  | `@ahernand53` | Asdrubal Hernandez | Líder del equipo; motor de riesgo, app e integración |
  | `@RockMake` | Duban Leonardo Ramirez Vasquez | Idea, conceptos y diseño |
  | `@LuisNunez3182` | Luis Ernesto Nuñez Celis | Validación del modelo y calidad de datos |

  El líder corrigió la primera lista, que incluía a todos los que tienen acceso al repositorio: otras dos cuentas con acceso «no estan en la hackaton» y no se mencionan. No se inventan nombres, cargos ni aportes. Sin pronombres ni palabras con género para las personas.
- **S3** README ordenado. Conserva todo lo que hoy dice y es cierto; solo reordena, corrige enlaces rotos y agrega lo que falta. Orden: título y una línea; insignias de CI y de la última versión; demo pública; qué es; entregables del reto 1; reto 2 (QVAC); cómo ejecutar; roles; estructura; salidas del motor; integración y despliegue continuos; versiones; equipo; más documentación. Cada afirmación debe poder comprobarse en el repositorio. Licencia MIT a nombre de Rade Studio, elegida por el líder: `LICENSE` en la raíz y una sección corta al final del README. Español llano, sin emoticonos.
- **S4** Integración continua. `clippy` corre con `-D warnings`: un aviso hace fallar el trabajo. `.github/workflows/ci.yml`, en cada pull request y en cada push a `main`. Cancela la corrida anterior de la misma rama.
  - `motor`: pruebas y `clippy` de `crates/riesgo` y `crates/clima`; regenerar `salidas/` con el CLI debe dejar `git status --short -- salidas` vacío.
  - `app`: `cargo test` y `cargo clippy --all-targets` en `app/`, con `DB_CONNECTION=sqlite`. Con un solo hilo de pruebas (`--test-threads=1`): con varios hilos falla a veces al arrancar por «the SQLite database is locked».
  - `web`: `npm ci`, `npm run check`, `npm run types:check` y `npm test` en `app/`.
  - Rust en la misma versión que el `Dockerfile` y Node en la misma versión mayor. Caché de compilación de Rust y de npm.
- **S5** Despliegue automático. Un trabajo `deploy` en el mismo flujo, solo en push a `main` y solo si pasaron los tres trabajos de S4. Sigue al repositorio hermano `Rade-Studio/vipe-pos-system` (`.github/workflows/ci.yml`), con los mismos nombres de secretos:
  - `POST {COOLIFY_URL}/api/v1/deploy?uuid={COOLIFY_APP_UUID_PRODUCTION}&force=false` con `Authorization: Bearer {COOLIFY_TOKEN}` (en esta versión de Coolify el `GET` responde «This endpoint has changed to a POST request»);
  - espera el resultado en `/api/v1/deployments/{deployment_uuid}` (`status`: `queued`, `in_progress`, `finished`, `failed`), con tope de 25 minutos; si falla o se agota, el trabajo falla;
  - al terminar comprueba `https://previene.radestudio.org/up` (200);
  - registra el despliegue en GitHub en el entorno `production` con esa URL;
  - no despliega si el push solo tocó documentación (`docs/**`, `odd/**`, `design/**`, `*.md`);
  - nunca imprime un secreto; si falta alguno, falla con un mensaje claro. Permisos mínimos por trabajo.
- **S6** Versiones. Etiquetas `vX.Y.Z` en la serie 0.1.x. `.github/workflows/release.yml`: al subir una etiqueta `v*.*.*` crea el release de GitHub con notas generadas. `CHANGELOG.md` en la raíz, en español, con el formato de Keep a Changelog: la versión 0.1.0 (2026-12-10) resume lo entregado, por áreas, a partir de los PR fusionados. La etiqueta `v0.1.0` la sube quien integra, después de fusionar.
- **S7** Ficha del repositorio (lo hace quien integra, con `gh`): página `https://previene.radestudio.org` y temas `hackathon`, `rust`, `react`, `typescript`, `inertiajs`, `maplibre`, `postgresql`, `docker`, `coolify`, `qvac`, `gestion-del-riesgo`, `barranquilla`, `civic-tech`, `sms`.
- **S8** Propiedades personalizadas. La organización no tenía ninguna; el líder eligió definir cuatro: `tipo` (producto, hackaton, libreria, plantilla, interno), `estado` (activo, mantenimiento, archivado), `stack` (varias: rust, react, typescript, laravel, python, dotnet, node) y `despliegue` (coolify, vercel, npm, ninguno). En este repositorio: `tipo=hackaton`, `estado=activo`, `stack=rust, react, typescript`, `despliegue=coolify`.
- **S9** Fuera de alcance: código de la app y del motor, protección de `main`, `CODEOWNERS`, accesos de personas. Ningún secreto en el repositorio.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2, S3, S6 | README ordenado con equipo y `CHANGELOG.md` | e08a95a |
| T2 | S4, S5, S6 | `.github/workflows/ci.yml` y `release.yml` | e08a95a |
| T3 | S5, S6, S7 | Secretos de Actions, ficha y temas, etiqueta `v0.1.0` y release | e08a95a |
| T4 | S8 | Propiedades personalizadas | e08a95a |

## Log

- **L1** (2026-12-10) Estado antes de empezar: sin flujos de Actions, sin etiquetas ni releases, sin temas ni página; `main` protegida con 1 aprobación y revisión de `CODEOWNERS` (`* @ahernand53`), por lo que los PR del propio líder se fusionan con `--admin`. Con acceso: `ahernand53` y `RockMake` (admin), `LuisNunez3182` (write) y otras dos cuentas (write) que no participan en la hackatón. En el historial solo hay commits de `ahernand53` y de `LuisNunez3182`.
- **L2** Coolify: la app `previene-app` usa fuente pública de GitHub sin webhook, así que su despliegue automático nunca se disparaba. Se despliega desde Actions, después de las pruebas. El token `deploy-token` del líder puede desplegar y leer el estado, y la API no le devuelve valores de variables secretas (comprobado: sin campos `value` ni `real_value`).
- **L3** (2026-12-10) Decisiones de T1 y T2 que las Specs no fijan:
  - Acciones: `actions/checkout@v4` y `actions/setup-node@v4` (las del hermano `vipe-pos-system`); `dtolnay/rust-toolchain@master` con `toolchain: '1.99'` y `clippy`; `Swatinem/rust-cache@v2`. Node 24 (`setup_24.x` del `Dockerfile`).
  - Cachés: `Swatinem/rust-cache` con `workspaces` `crates/riesgo` y `crates/clima` en `motor` y `app` en `app` (clave por defecto: toolchain, `Cargo.lock` y trabajo); npm con `cache: npm` y `cache-dependency-path: app/package-lock.json`.
  - Concurrencia: grupo `ci-<flujo>-<PR o ref>` con `cancel-in-progress`; `deploy` tiene su propio grupo `deploy-production` sin cancelar, para no cortar un despliegue a medias.
  - Precisión del líder a S5: los tres secretos (`COOLIFY_URL`, `COOLIFY_TOKEN`, `COOLIFY_APP_UUID_PRODUCTION`) son secretos del entorno `production` de GitHub, al que solo `main` puede desplegar. `deploy` declara `environment: {name: production, url: https://previene.radestudio.org}`, y esa declaración es la que registra el despliegue en GitHub: no se crean despliegues por la API como en el hermano.
  - `deploy` solo corre si `github.repository == 'Rade-Studio/hkton-rade'` (no en forks), además de push a `main`. Permisos: `contents: read` en todo el flujo; `release.yml` con `contents: write`.
  - Omisión por documentación: checkout con `fetch-depth: 0` y `git diff --name-only <before> <sha>`; se omite solo si todos los archivos casan `^(docs/|odd/|design/)` o `\.md$`. Se despliega si el push es forzado, si `before` está vacío o es cero, si el diff falla o si la lista sale vacía.
  - Coolify: el token llega a `curl` por un descriptor (`-H @<(printf ...)`), no por la línea de comandos; `--fail-with-body` y `--max-time 30`; el POST no se reintenta; las lecturas de estado con `--retry 3`. Sondeo de 150 consultas cada 10 s (25 min) y `timeout-minutes: 30` en el trabajo; `failed` o `cancelled*` fallan. Luego `/up` hasta 12 intentos cada 10 s (2 min).
  - Tiempos máximos: `motor` 30 min, `app` 45 min (las pruebas con un hilo tardan unos 7 min en local), `web` 15 min, `release` 5 min.
  - Licencia: el líder eligió MIT a nombre de Rade Studio (`LICENSE` en la raíz), lo que reemplaza la frase de S3 sobre la licencia; el README la enlaza y aclara que `app/LICENSE.md` es la del esqueleto de Laravel.
  - Equipo: por corrección del líder, el README nombra solo a `@ahernand53`, `@RockMake` y `@LuisNunez3182`; S2 queda por actualizar.
  - CHANGELOG: la configuración del repositorio entra en 0.1.0, porque la etiqueta `v0.1.0` se sube después de fusionar este PR.
- **L4** (2026-12-10) Hecho en GitHub por quien integra, antes del PR: página y 14 temas (S7); esquema de propiedades en la organización y valores en este repositorio (S8); entorno `production` restringido a la rama `main`, con los tres secretos de Coolify. `COOLIFY_TOKEN` es el `deploy-token` del líder, no su token principal. `clippy` quedó con `-D warnings` tras comprobar en local que los tres pasan sin avisos.
- **L5** (2026-12-10) Primera corrida en GitHub (PR #68): `app` en curso; `motor` y `web` fallaron por dos cosas que en local no se ven.
  - `web`: `npm test` no arranca en CI: «You should not run the Vite HMR server in CI environments» (`laravel-vite-plugin` detecta la variable `CI`). Se pone `LARAVEL_BYPASS_ENV_CHECK=1` solo en ese paso.
  - `motor`: al regenerar `salidas/` en el corredor de GitHub, `salidas/plan.json` cambió en 2 líneas. Son números con todos sus decimales que difieren en el último según el procesador. La comprobación pasa a ser `scripts/ci/salidas_al_dia.py`: textos iguales y números iguales con tolerancia de 1e-9. Probado en local: sin cambios pasa; un número movido en el último decimal pasa; un número movido un 0,1 %, un texto cambiado y un archivo nuevo fallan. No se tocó el motor.
- **L6** (2026-12-10) El líder, al ver el primer despliegue automático: «esta corriendo 2 veces las pruebas, en el push lo hace nuevamente y no usa cache o algo, asi es muy dificil porque entonces son 20min cada despliegue». Cambia S5: el trabajo `deploy` ya no espera a `motor`, `app` y `web` en `main`.
  - Las pruebas se exigen una vez, en el pull request: `motor`, `app` y `web` pasan a ser comprobaciones obligatorias para fusionar en `main`.
  - En `main` siguen corriendo en paralelo con el despliegue, sin frenarlo: avisan si algo se rompió y dejan la caché de compilación. Las cachés de un pull request no las puede leer `main`, y las de `main` sí las leen los pull requests; por eso las dos primeras corridas compilaron desde cero (10 minutos el trabajo `app`).
  - Si la construcción en Coolify falla, sigue en línea la versión anterior.
