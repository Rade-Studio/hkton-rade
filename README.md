<div align="center">

<img src="docs/img/banner.svg" alt="Jiala: anticipar para proteger. Prevención del riesgo por zona, del plan con presupuesto al aviso a la comunidad" width="100%">

<p><b>Jiala</b> es una herramienta web para planear la prevención del riesgo por zona: mapa de inmuebles en zona de amenaza, puntaje de riesgo explicable (0–100), plan por zona (mitigar, reubicar, vigilar y controlar la ocupación, comunicar), orden de intervención y meta de reducción.</p>

<p>
<a href="https://github.com/Rade-Studio/hkton-rade/actions/workflows/ci.yml?query=branch%3Amain"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/Rade-Studio/hkton-rade/ci.yml?branch=main&style=flat-square&label=CI"></a>
<a href="https://github.com/Rade-Studio/hkton-rade/releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/Rade-Studio/hkton-rade?style=flat-square&label=versi%C3%B3n"></a>
<a href="LICENSE"><img alt="Licencia MIT" src="https://img.shields.io/badge/licencia-MIT-033b37?style=flat-square"></a>
<a href="https://previene.radestudio.org"><img alt="Demo en línea" src="https://img.shields.io/badge/demo-en%20l%C3%ADnea-02756c?style=flat-square"></a>
</p>

<p>
<img alt="Rust" src="https://img.shields.io/badge/Rust-1.99-15191e?style=flat-square&logo=rust&logoColor=white">
<img alt="React" src="https://img.shields.io/badge/React-15191e?style=flat-square&logo=react&logoColor=white">
<img alt="TypeScript" src="https://img.shields.io/badge/TypeScript-15191e?style=flat-square&logo=typescript&logoColor=white">
<img alt="PostgreSQL" src="https://img.shields.io/badge/PostgreSQL-15191e?style=flat-square&logo=postgresql&logoColor=white">
<img alt="Docker" src="https://img.shields.io/badge/Docker-15191e?style=flat-square&logo=docker&logoColor=white">
<img alt="MapLibre" src="https://img.shields.io/badge/MapLibre-15191e?style=flat-square&logo=maplibre&logoColor=white">
<img alt="QVAC" src="https://img.shields.io/badge/QVAC-Tether-15191e?style=flat-square">
</p>

</div>

## Contenido

- [Qué es](#qué-es) · [Qué resuelve](#qué-resuelve) · [Funciones por rol](#funciones-por-rol) · [Capturas](#capturas)
- [Entregables del reto](#entregables-del-reto) · [Reto 2: QVAC](#reto-2-sé-tu-propio-centro-de-datos-qvac-by-tether) · [Arquitectura](#arquitectura)
- [Cómo ejecutar](#cómo-ejecutar) · [Roles](#roles) · [Estructura](#estructura) · [Salidas del motor](#salidas-del-motor-salidas)
- [Integración y despliegue continuos](#integración-y-despliegue-continuos) · [Versiones](#versiones) · [Equipo](#equipo) · [Más documentación](#más-documentación) · [Licencia](#licencia)

## Qué es

Hackatón Territorios Inteligentes — Reto Prevención del Riesgo en el Territorio. Todos los datos de `docs/sample_datos_reto_prevencion/` son **sintéticos** y los entrega el organizador.

Demo pública: https://previene.radestudio.org (despliegue en [docs/despliegue.md](docs/despliegue.md)).

<p align="center">
<img src="docs/img/planeacion-mapa.png" alt="Vista de Planeación: plano de Barranquilla con las zonas de amenaza en trama, inmuebles coloreados por nivel y el resumen con 88 inmuebles en riesgo crítico" width="900">
</p>

Las capturas usan los datos sintéticos del reto.

## Qué resuelve

Responde en minutos dos preguntas: ¿qué zonas se atienden primero, con qué medida y por qué?, y ¿cuántos inmuebles críticos bajarían de nivel si se ejecuta el plan?

Con el sample del reto, el motor clasifica 910 inmuebles (4.560 personas) en 14 zonas: 88 en nivel crítico, 245 alto, 311 medio y 266 bajo ([salidas/indicadores.json](salidas/indicadores.json)). Con el plan completo, los inmuebles críticos pasarían de 88 a 2 y las personas en riesgo crítico de 711 a 19 ([salidas/plan.json](salidas/plan.json), campo `meta`).

## Funciones por rol

**Planeación.** Mapa con inmuebles por nivel y la explicación de cada puntaje; plan por zona con presupuesto y meta; tres estrategias con el mismo monto y aprobación de una de ellas; segunda opinión con IA; condición de hoy y escenarios de lluvia; carga y versiones de datos; avisos por SMS ([docs/demo.md](docs/demo.md), rutas en [docs/integracion.md](docs/integracion.md)).

**Campo.** Lista de inmuebles pendientes de visita, con búsqueda por código, dirección o barrio, y registro de la visita; avance de las intervenciones aprobadas ([docs/visitas-de-campo.md](docs/visitas-de-campo.md)).

**Ciudadanía.** Sin sesión: «Tu hogar frente al riesgo», en cinco pasos, con agregados por barrio o zona; con la clave que deja la visita, el nivel y la medida de la propia vivienda, sin datos de las personas; ficha imprimible ([docs/demo.md](docs/demo.md)).

## Capturas

<table>
<tr>
<td width="50%" valign="top"><img src="docs/img/plan-estrategias.png" alt="Hoja Plan: orden de las zonas con su medida y las tres estrategias con 45 mil millones (más críticos primero, más vulnerables primero, mejor costo-beneficio)" width="100%"><br><sub>Planeación, hoja Plan: zonas en orden, con su medida, y tres estrategias con el mismo monto.</sub></td>
<td width="50%" valign="top"><img src="docs/img/segunda-opinion.png" alt="Segunda opinión de la IA con el veredicto «Revisar antes de aprobar», una objeción de gravedad media y la evidencia del motor por zona" width="100%"><br><sub>Segunda opinión (reto 2): veredicto, objeciones y evidencia sacada del motor.</sub></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/img/campo.png" alt="Vista de Campo: mapa con la hoja Visitas, 314 pendientes y la lista de inmuebles con el botón Realizar visita" width="100%"><br><sub>Campo: visitas pendientes y búsqueda de inmuebles.</sub></td>
<td width="50%" valign="top"><img src="docs/img/ciudadania.png" alt="Vista ciudadana «Tu hogar frente al riesgo» con cinco pasos y los botones Empezar y Reportar un riesgo" width="100%"><br><sub>Ciudadanía: cinco pasos, solo datos agregados por zona o barrio.</sub></td>
</tr>
<tr>
<td colspan="2" align="center"><img src="docs/img/ciudadania-celular.png" alt="La vista ciudadana en un celular, con los cinco pasos y los botones a todo el ancho" width="260"><br><sub>Ciudadanía en el celular.</sub></td>
</tr>
</table>

## Entregables del reto

Índice formal de los entregables: [docs/entregables/README.md](docs/entregables/README.md).

| # | Entregable | Documento | Evidencia |
|---|---|---|---|
| 1 | Prototipo funcional | [docs/entregables/01-prototipo.md](docs/entregables/01-prototipo.md) | https://previene.radestudio.org · código en `app/` |
| 2 | Modelo de clasificación y resultados | [docs/entregables/02-modelo-de-riesgo.md](docs/entregables/02-modelo-de-riesgo.md) | [salidas/resultados.csv](salidas/resultados.csv) · detalle técnico en [crates/riesgo/README.md](crates/riesgo/README.md) |
| 3 | Plan de prevención por zona y meta de reducción | [docs/entregables/03-plan-de-prevencion.md](docs/entregables/03-plan-de-prevencion.md) | [salidas/plan.json](salidas/plan.json) · [salidas/indicadores.json](salidas/indicadores.json) |
| 4 | Documento de integración | [docs/integracion.md](docs/integracion.md) | Catastro, SISBÉN, POT, emergencias y Ley 1581 |
| 5 | Pitch con demo en vivo | [docs/entregables/05-pitch.md](docs/entregables/05-pitch.md) | Guion de la demo: [docs/demo.md](docs/demo.md) |
| Reto 2 | QVAC by Tether | [docs/entregables/reto-2-qvac.md](docs/entregables/reto-2-qvac.md) | Arquitectura: [docs/arquitectura-ia.md](docs/arquitectura-ia.md) · configuración: [docs/despliegue.md](docs/despliegue.md) |

## Reto 2: «Sé tu propio Centro de Datos» (QVAC by Tether)

Antes de aprobar un presupuesto, Planeación puede pedir una **segunda opinión**: un modelo servido con QVAC interroga al motor de riesgo con herramientas y ataca la estrategia elegida. La IA no calcula ni decide: toda cifra en pantalla sale del motor y una persona aprueba.

- **Inferencia:** solo en el servidor de inferencia de QVAC que la organización pone a disposición de los equipos (modelo Qwen3.8-27B-Q4_K_M, que el servidor anuncia como `qwen4-mtp`), por su API compatible con OpenAI y con llamadas a herramientas. Ninguna nube de inferencia ni API de pago.
- **Documento del entregable:** [docs/entregables/reto-2-qvac.md](docs/entregables/reto-2-qvac.md).
- **Ruta de datos e inferencia, privacidad y límites:** [docs/arquitectura-ia.md](docs/arquitectura-ia.md).
- **Configuración:** variables `QVAC_URL`, `QVAC_API_KEY` y `QVAC_MODELO` ([docs/despliegue.md](docs/despliegue.md)). Sin ellas la app funciona igual y la IA no aparece.
- **Uso:** entrar como Planeación, abrir la hoja Plan, encender «IA» y pulsar «Pedir segunda opinión».

### La IA que explica la decisión a la comunidad

La misma tubería verificada sirve para cerrar el ciclo con los vecinos. En todos los casos el motor calcula, la IA solo redacta, y nada llega a la comunidad sin que Planeación lo revise y lo publique.

| Función | Qué hace | Dónde |
|---|---|---|
| Boletín por zona | Redacta, para cada zona con intervención, qué se decidió y qué hacer mientras. Planeación lo edita, lo publica o lo retira, y puede enviarlo por SMS. | Hoja Plan; ficha pública de la zona y «Mi vivienda» |
| Biblioteca de explicaciones | Una explicación por cada combinación de amenaza, nivel y medida, generada de antemano y aprobada una por una. «Mi vivienda» la muestra sin llamar nunca al modelo. | Hoja Datos; «Mi vivienda» |
| Última opinión guardada | Muestra la última segunda opinión sin depender del servidor de IA. | Hoja Plan |
| Acta de la decisión | Documento interno con las cifras de la decisión, descargable en Markdown. Sale también con la IA apagada. | Hoja Plan |

- **Cifras:** solo entran con marcas que el código reemplaza por el valor del motor. Un dígito escrito por el modelo, o por quien edita, invalida el texto.
- **Acciones de seguridad:** no las escribe el modelo. Elige entre guías con fuente oficial revisadas por una persona ([app/data/guias.json](app/data/guias.json)) y el código pone el texto con su fuente.
- **Respaldo sin IA:** si el modelo falla o no pasa la verificación, una plantilla fija produce el texto. Lo publicado y lo aprobado sigue visible con la IA apagada.
- **Requisitos y decisiones:** [docs/requerimientos/reto2-ia-comunidad.md](docs/requerimientos/reto2-ia-comunidad.md).

<table>
  <tr>
    <td width="50%"><img src="docs/img/boletin-editor.png" alt="Editor de un boletín por zona con contadores de longitud, elección de guías y vista previa de cómo lo verá la comunidad" width="100%"><br><sub>Editor del boletín, con la vista previa para la comunidad.</sub></td>
    <td width="50%"><img src="docs/img/mi-vivienda-explicacion.png" alt="Pantalla Mi vivienda con el bloque Explícamelo: resumen, por qué y acciones con su fuente" width="100%"><br><sub>«Mi vivienda» con la explicación aprobada y sus fuentes.</sub></td>
  </tr>
</table>

## Arquitectura

La app usa el motor y el clima como bibliotecas, en el mismo binario. Detalle en [docs/arquitectura-y-equipo.md](docs/arquitectura-y-equipo.md).

```mermaid
flowchart LR
    datos["Datos del reto (CSV y GeoJSON)"] --> motor["Motor de riesgo (crates/riesgo)"]
    motor --> salidas["salidas/"]
    meteo["Open-Meteo y NASA POWER"] --> clima["Clima (crates/clima)"]
    subgraph app["App Laravel Rust"]
        servidor["Servidor (Axum)"]
        web["Inertia y React"]
    end
    motor --> servidor
    clima --> servidor
    servidor <--> db[("PostgreSQL")]
    servidor --> telnyx["SMS por Telnyx"]
    servidor <--> qvac["Servidor de inferencia QVAC"]
    servidor --> web
    web --> planeacion["Planeación"]
    web --> campo["Campo"]
    web --> ciudadania["Ciudadanía"]
```

## Cómo ejecutar

Motor (desde la raíz):

```bash
cargo test --manifest-path crates/riesgo/Cargo.toml
cargo run --release --manifest-path crates/riesgo/Cargo.toml -- --datos docs/sample_datos_reto_prevencion --salida salidas
```

App (desde `app/`; requiere el CLI de Laravel: `curl -fsSL https://laravel.com/install.sh | sh`):

```bash
cp .env.example .env    # ajusta DB_CONNECTION=sqlite / DATABASE_URL (ver docs/para-el-equipo.md)
laravel migrate
laravel dev             # http://127.0.0.1:8000
```

## Roles

| Rol | Qué ve |
|---|---|
| `planeacion` | Todo: inmuebles, plan, carga de datos, escenarios de lluvia y avisos por SMS |
| `campo` | Lo necesario para las visitas de campo |
| `publico` (o sin sesión) | Solo agregados por zona o barrio |

## Estructura

| Carpeta | Qué es |
|---|---|
| `crates/riesgo/` | Motor de riesgo en Rust puro: limpieza, puntaje, explicación, plan y meta. CLI que genera `salidas/` |
| `crates/clima/` | Reglas de lluvia y clima por zona (Open-Meteo, NASA POWER) |
| `app/` | App Laravel Rust (Inertia + React + TypeScript). Usa el motor en el mismo binario |
| `salidas/` | Archivos generados por el motor |
| `docs/` | Datos del reto, arquitectura, guías y documento de integración |
| `design/` | Referencias de diseño de la interfaz |
| `odd/` | Tareas y especificaciones de trabajo |
| `.github/workflows/` | Integración continua, despliegue y releases |
| `Dockerfile` | Imagen para el despliegue en Coolify |

## Salidas del motor (`salidas/`)

| Archivo | Qué es |
|---|---|
| `resultados.csv` | Entregable 2: puntaje, nivel y prioridad de cada inmueble |
| `plan.json` | Entregable 3: plan por zona y meta de reducción |
| `indicadores.json`, `calidad.json`, `inmuebles.json`, `pesos.json`, `zonas.geojson` | Indicadores, reporte de calidad, detalle por inmueble, pesos y capa de zonas ([crates/riesgo/README.md](crates/riesgo/README.md)) |
| `robustez.json` | Cuánto aguanta el nivel de cada inmueble si cambian pesos, umbrales y datos rellenados (200 corridas con semilla fija) |

## Integración y despliegue continuos

El flujo [.github/workflows/ci.yml](.github/workflows/ci.yml) corre en cada pull request y en cada push a `main`. En un pull request, una corrida nueva cancela la anterior; en `main` no se cancela ninguna, para no cortar un despliegue en curso. Usa Rust 1.99 (la versión del `Dockerfile`) y Node 24, con caché de compilación de Rust y de npm.

| Trabajo | Qué hace |
|---|---|
| `motor` | `cargo test` y `cargo clippy --all-targets -- -D warnings` de `crates/riesgo` y `crates/clima`; regenera `salidas/` con el CLI y falla si cambia algo más que el último decimal de un número ([scripts/ci/salidas_al_dia.py](scripts/ci/salidas_al_dia.py)) |
| `app` | `cargo test` y `cargo clippy --all-targets -- -D warnings` en `app/`, con `DB_CONNECTION=sqlite` |
| `web` | `npm ci`, `npm run check`, `npm run types:check` y `npm test` en `app/` |
| `deploy` | Solo en push a `main`: pide el despliegue a Coolify, espera su resultado (hasta 25 minutos), comprueba que https://previene.radestudio.org/up responda 200 y queda registrado en el entorno `production` de GitHub. No despliega si el push solo tocó documentación (`docs/`, `odd/`, `design/`, `*.md`) |

Las pruebas se exigen una vez, en el pull request: `motor`, `app` y `web` son comprobaciones obligatorias para fusionar en `main`. Al fusionar, el despliegue empieza sin esperarlas; en `main` vuelven a correr en paralelo para avisar si algo se rompió y dejar la caché de compilación. Si la construcción en Coolify falla, sigue en línea la versión anterior.

Los secretos `COOLIFY_URL`, `COOLIFY_TOKEN` y `COOLIFY_APP_UUID_PRODUCTION` son del entorno `production` de GitHub y nunca se guardan en el repositorio.

## Versiones

Las versiones usan etiquetas `vX.Y.Z` (serie 0.1.x). Para publicar una: se fusiona el PR con la entrada nueva en [CHANGELOG.md](CHANGELOG.md) y quien integra sube la etiqueta desde `main` (por ejemplo `git tag v0.1.0` y `git push origin v0.1.0`). El flujo [.github/workflows/release.yml](.github/workflows/release.yml) crea entonces el release de GitHub con notas generadas; si ya existe, no hace nada.

## Equipo

<div align="center">

| | Integrante | Nombre | Aporte |
|:---:|---|---|---|
| <img src="https://github.com/ahernand53.png?size=120" alt="Foto de perfil de @ahernand53" width="60"> | [@ahernand53](https://github.com/ahernand53) | Asdrubal Hernandez | Líder del equipo; motor de riesgo, app e integración |
| <img src="https://github.com/RockMake.png?size=120" alt="Foto de perfil de @RockMake" width="60"> | [@RockMake](https://github.com/RockMake) | Duban Leonardo Ramirez Vasquez | Idea, conceptos y diseño |
| <img src="https://github.com/LuisNunez3182.png?size=120" alt="Foto de perfil de @LuisNunez3182" width="60"> | [@LuisNunez3182](https://github.com/LuisNunez3182) | Luis Ernesto Nuñez Celis | Validación del modelo y calidad de datos |

</div>

## Más documentación

- Entregables del reto: [docs/entregables/README.md](docs/entregables/README.md)
- Contexto normativo e institucional: [docs/investigacion-contexto.md](docs/investigacion-contexto.md)
- Arquitectura y decisiones: [docs/arquitectura-y-equipo.md](docs/arquitectura-y-equipo.md) · Decisión del plan: [docs/decision-del-plan.md](docs/decision-del-plan.md)
- Clima y alertas por lluvia: [docs/integracion-clima.md](docs/integracion-clima.md) · Despliegue: [docs/despliegue.md](docs/despliegue.md)
- Carga de datos: [docs/carga-de-datos.md](docs/carga-de-datos.md) · Avisos por SMS: [docs/avisos-sms.md](docs/avisos-sms.md) · Visitas: [docs/visitas-de-campo.md](docs/visitas-de-campo.md)
- Memoria compartida (Engram, proyecto `hkton-rade`): [docs/guia-engram.md](docs/guia-engram.md)
- Historial de cambios: [CHANGELOG.md](CHANGELOG.md)

## Licencia

MIT, a nombre de Rade Studio: ver [LICENSE](LICENSE). `app/LICENSE.md` es la licencia del esqueleto de Laravel del que partió la app.
