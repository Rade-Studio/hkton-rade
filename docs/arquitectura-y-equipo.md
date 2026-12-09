# Arquitectura, contrato y reparto del equipo

## Decisión: motor de riesgo en el mismo binario, pero como crate propio

```
           ┌──────────────── un solo binario (Coolify) ────────────────┐
 Navegador │  app/  Laravel Rust                                        │
 React +   │   ├─ rutas web (Inertia) y API REST / GeoJSON              │
 MapLibre ─┼──▶├─ políticas por rol: funcionario / público              │
           │   ├─ notificaciones: correo (Resend) y SMS (Telnyx)        │
           │   ├─ tarea programada: lluvia vs. umbral → alerta          │
           │   └─ llama en memoria a ──┐                                │
           │                           ▼                                │
           │  crates/riesgo/  (Rust puro, sin framework)                │
           │   limpiar() → puntuar() → explicar() → planear() → meta()  │
           └────────────────────────────────────────────────────────────┘
                   │                                    │
                   ▼                                    ▼
            SQLite / Postgres                 CLI `riesgo` → salidas/*.csv
```

- **Mismo binario**: `app/Cargo.toml` depende de `riesgo = { path = "../crates/riesgo" }`. Es una llamada a función, sin HTTP ni segundo servicio que desplegar.
- **Crate separado**: el motor no importa nada de Laravel. Se prueba con `cargo test -p riesgo`, genera los entregables 2 y 3 con su CLI aunque la web falle, y no se rompe si la beta de Laravel Rust cambia su API.
- **Lo que NO hacemos**: escribir el modelo dentro de handlers o modelos de Laravel.
- **Rendimiento**: 910 inmuebles se calculan en milisegundos. El motor corre al arrancar y cada vez que se simula una medida («¿y si reubico esta zona?»).

## Contrato de datos (definirlo en la primera hora)

El frontend arranca con un JSON de ejemplo en `app/resources/js/fixtures/` mientras el motor se termina. Forma mínima:

```jsonc
// GET /api/inmuebles  (solo rol funcionario)
{ "id": "INM-00001", "lat": 10.967, "lon": -74.781, "id_zona": "ZI-01",
  "barrio": "San Isidro", "localidad": "Localidad Suroriente", "tipo_amenaza": "inundacion",
  "puntaje": 87.4, "nivel": "critico", "prioridad": 12,
  "aportes": [ { "variable": "distancia_cauce_m", "valor": 12, "puntos": 31.0, "texto": "A 12 m del cauce" } ],
  "personas": 7, "menores_5": 2, "adultos_mayores": 1, "discapacidad": 0,
  "medida": "reubicar", "puntaje_con_plan": 0.0, "nivel_con_plan": "sin_exposicion",
  "calidad": ["coordenadas_invertidas_corregidas"] }

// GET /api/zonas.geojson        (público: solo agregados por zona)
// GET /api/plan                 (zona, medida, regla, orden, inmuebles, personas, costo, meta)
// GET /api/indicadores          (conteos por nivel, población vulnerable, meta de reducción)
// GET /api/calidad              (cada error detectado, cuántos y la regla aplicada)
```

## Reparto

| Persona | Rol | Entrega |
|---|---|---|
| **Líder (dominio)** | Motor de riesgo y plan | `crates/riesgo`: limpieza, pesos, niveles, reglas del plan, meta de reducción, `salidas/`. Documento del modelo. Pitch. |
| **hkton-dev1** | Backend y despliegue | App Laravel Rust, login con 2 roles, endpoints del contrato, Dockerfile y Coolify, correo y SMS, alerta por lluvia. |
| **hkton-dev2** | Frontend y experiencia | Mapa MapLibre, lista con filtros, panel de explicación, cortina antes/después, vista pública, ficha imprimible. |
| Compartido | Documento de integración | Cada uno escribe su sección; el líder revisa. |

## Cronograma

| Cuándo | Hito |
|---|---|
| Hoy, primera hora | Contrato JSON acordado · app Laravel Rust creada y arrancando · motor leyendo CSV |
| Hoy, mediodía | **Despliegue vacío en Coolify con URL pública** (sacar el riesgo de despliegue temprano) |
| Hoy, tarde | Puntaje + explicación · mapa con zonas y puntos · login con roles |
| Hoy, noche | Plan por zona + meta · cortina antes/después · notificaciones en modo log |
| Mañana, temprano | Correo y SMS reales a números/correos de prueba del equipo · alerta por lluvia · documento de integración |
| Mañana, antes del cierre | Congelar código · ensayar demo de 5 min · respaldo en video por si falla la red |

## Cuentas y configuración externas

| Servicio | ¿Cuenta? | Qué configurar | Quién |
|---|---|---|---|
| Laravel Rust / Laravel CLI | No (código abierto) | Instalar el CLI localmente | dev1 |
| Laravel Cloud | No se usa | — | — |
| MapLibre + mapa base (OpenFreeMap) | No | — | dev2 |
| GitHub | Ya existe | Repo `Rade-Studio/hkton-rade` | líder |
| Coolify (VPS RADE2) | Ya existe | App desde el repo con Dockerfile, variables de entorno, dominio, volumen para la BD | dev1 |
| **Resend** (correo) | **Sí** | API key; verificar un dominio por DNS para enviar a cualquier correo (sin dominio solo envía a la cuenta dueña) | dev1, hoy |
| **Telnyx** (SMS) | **Sí** | API key, número o remitente, perfil de mensajería, saldo; puede pedir verificación de identidad | líder, **crear ya** |
| Engram Cloud | Ya existe | Ver `guia-engram.md` | todos |

Laravel Rust solo trae Telnyx para SMS. Si Telnyx no queda listo a tiempo, la demo usa el sender `log` y muestra los mensajes en una bandeja simulada dentro de la app; el reto acepta notificaciones simuladas.

## Reglas de privacidad que el código debe cumplir

- Vista pública: solo agregados por zona o barrio. Nunca hogares ni inmuebles individuales.
- Dos roles como mínimo: funcionario y consulta pública.
- Mensajes a un hogar solo si `acepta_notificaciones = True`. Las alertas generales por zona no tienen esa restricción.
- Destinatarios reales solo de prueba: correos y teléfonos del propio equipo, nunca datos del sample como si fueran reales.
