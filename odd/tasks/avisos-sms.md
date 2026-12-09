# avisos-sms: avisos por SMS a los hogares con Telnyx

Bonus del reto: notificar a los hogares que aceptaron (`acepta_notificaciones = True`) cuando la lluvia supera el umbral de su zona.
El SMS sale con Telnyx (perfil de mensajería «hkton-rade»). Los teléfonos del sample son ficticios, así que los envíos reales van solo a celulares del equipo.

## Specs

- **S1** «ayudame a configurar lo de los mensajes» (Telnyx, perfil «hkton-rade»).
- **S2** Decisiones del líder (2026-12-09):
  - Disparo: «Botón «Enviar aviso» + automático». Planeación envía desde Condición de hoy y Escenarios, y una tarea cada hora avisa sola cuando la lluvia pasa el umbral de una zona.
  - Destinatarios: «Lista de prueba del equipo». El aviso se calcula para los hogares que aceptaron, pero el SMS real va a 1–3 celulares del equipo (`TELNYX_DESTINOS_PRUEBA`). La app muestra a cuántos hogares habría llegado.
  - Canal: «Solo SMS por ahora».
- **S3** Reglas del reto (AGENTS.md):
  - Mensajes a un hogar solo si `acepta_notificaciones = True`.
  - Destinatarios reales: solo teléfonos del propio equipo.
  - Nunca se exponen teléfono, canal, sexo ni edad del jefe de hogar.
  - Secretos nunca en el repo.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S1–S3 | Envío con Telnyx, registro de avisos, botón «Enviar aviso» (solo planeación), tarea automática cada hora con anti-repetición por zona, modo registro sin claves, configuración en Coolify y guía | pendiente |

## Log

- **L1** Pedido del líder (2026-12-09): «ayudame a configurar lo de los mensajes», con captura de Telnyx: Messaging Profiles → «hkton-rade», activo, sin webhook y con 0 números.
- **L2** Telnyx y Colombia:
  - Colombia no respeta remitentes alfanuméricos; los reemplaza por un número local.
  - Se puede enviar desde un número largo comprado en Telnyx.
  - El perfil debe permitir Colombia en «Allowed Destinations».
  - Las cuentas sin verificar (Level 1) no envían a destinos internacionales y se limitan a 50 mensajes al día. Fuentes: support.telnyx.com (Colombia SMS Guidelines, Account Verification, Setting Up a Messaging Profile).
