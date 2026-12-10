# Entregable 1. Prototipo funcional

## Acceso

- **Aplicación desplegada:** https://previene.radestudio.org
- **Código fuente:** repositorio público [Rade-Studio/hkton-rade](https://github.com/Rade-Studio/hkton-rade), con licencia MIT.

Credenciales de demostración para el jurado:

| Perfil | Usuario | Contraseña | Acceso |
|---|---|---|---|
| Planeación | `planeacion@previene.test` | `q2x7x3E6MfO5jeTV` | Mapa, plan, presupuesto, calidad de datos, carga de datos, escenarios y avisos |
| Campo | `campo@previene.test` | `w9VNZmmARCWOu42q` | Visitas técnicas desde el celular |
| Público | `publico@previene.test` | `hXEiaUVzVS6Ab0tA` | Solo agregados por zona o barrio; también se puede entrar sin sesión |

Las contraseñas se configuran en el despliegue con las variables `DEMO_CLAVE_*` (ver [../despliegue.md](../despliegue.md)). Son exclusivas de esta demostración, que usa datos ficticios.

## Funcionalidades obligatorias

| Requisito del reto | Implementación |
|---|---|
| Cargar y limpiar el sample | El motor detecta y trata los errores del sample con reglas auditables. Cada regla informa su conteo, los registros afectados y la acción tomada (hoja «Calidad de datos»). La carga de nuevos archivos es versionada y se puede revertir |
| Mapa interactivo | Plano real de Barranquilla con los polígonos de amenaza alta y media, los cauces y los inmuebles coloreados por nivel de riesgo |
| Puntaje 0–100 y nivel | Crítico, alto, medio o bajo, a partir de la amenaza y de la vulnerabilidad física y social ([02-modelo-de-riesgo.md](02-modelo-de-riesgo.md)) |
| Lista priorizada con filtros | Por localidad, barrio, zona y tipo de amenaza |
| Explicación por inmueble | Puntos que aporta cada variable al puntaje |
| Plan por zona | Medida, inmuebles y personas cubiertas, orden de intervención y regla que lo justifica ([03-plan-de-prevencion.md](03-plan-de-prevencion.md)) |
| Indicadores y meta | Críticos que bajan de nivel y población vulnerable (menores de 5 años, adultos mayores y personas con discapacidad) en riesgo crítico |

## Funcionalidades adicionales (bonus)

- **Avisos por SMS (Telnyx):** manuales y automáticos para las zonas en alerta, solo a hogares que aceptaron notificaciones. En la demostración, el envío real llega únicamente a los teléfonos del equipo.
- **Alerta por lluvia:** comparación con el umbral de cada zona, a partir de estaciones propias, el historial de Open-Meteo, un pronóstico de 72 horas o un escenario escrito a mano.
- **Costeo del plan** con los costos de referencia del sample, y comparación entre mitigar y reubicar.
- **Detección de construcciones nuevas:** las 41 construcciones de 2026 en zona de amenaza pasan a la medida «vigilar y controlar ocupación».
- **Ficha imprimible para la familia** y consulta «Mi vivienda» con dirección y clave de visita, sin datos de las personas.
- **Interfaz** diseñada como una plancha de planeación, en la que ningún nivel se distingue solo por el color.

## Arquitectura y tecnología

- **Motor de riesgo** ([`crates/riesgo`](../../crates/riesgo)): Rust puro, sin framework. Hace la limpieza, el puntaje, la explicación, el plan y la meta.
- **Aplicación** ([`app/`](../../app)): Laravel Rust 0.3 (Axum y Tokio), Inertia, React y TypeScript. La aplicación llama al motor en memoria, así que se despliega como un único ejecutable.
- **Datos:** PostgreSQL en producción y SQLite en desarrollo y pruebas.
- **Despliegue:** imagen Docker publicada automáticamente en Coolify en cada cambio de la rama principal, después de las pruebas de integración continua.

## Ejecución local

```bash
# Motor: genera salidas/ a partir del sample
cargo run --release --manifest-path crates/riesgo/Cargo.toml -- --datos docs/sample_datos_reto_prevencion --salida salidas

# Aplicación (desde app/; requiere el CLI de Laravel)
cp .env.example .env
laravel migrate
laravel dev   # http://127.0.0.1:8000
```

La configuración completa de la base de datos está en [../para-el-equipo.md](../para-el-equipo.md).
