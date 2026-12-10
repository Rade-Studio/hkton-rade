# Despliegue en Coolify

Servidor: `radevps2` (Coolify en https://coolify.radestudio.org). URL pública: https://previene.radestudio.org.

## 1. Base de datos

Crea un recurso **PostgreSQL** aparte en el mismo proyecto y la misma red de Coolify que la app. Copia su URL interna (`postgres://usuario:clave@host-interno:5432/base`) para `DATABASE_URL`.

## 2. Aplicación

- Fuente: este repositorio, rama `main`.
- Build pack: **Dockerfile** (`Dockerfile` en la raíz; contexto de build: raíz del repo).
- Puerto expuesto: **8000**.
- Dominio: `https://previene.radestudio.org`.
- Volumen persistente: **`/app/storage/app`** (cargas de datos).
- Healthcheck: `GET /up` (ya está en la imagen).

Al arrancar, la imagen corre `migrate --force`, luego `db:seed --force` (idempotente: crea o actualiza los tres usuarios de demostración) y luego sirve la app. Los datos del sample, el clima y el mapa OSM van dentro de la imagen (`PANEL_DATOS`, `PANEL_CLIMA`, `PANEL_OSM` ya definidos).

## 3. Variables de entorno

| Variable | Valor | ¿Secreta? |
|---|---|---|
| `APP_KEY` | `base64:` + 32 bytes aleatorios (`openssl rand -base64 32`). **Estable**: no la cambies entre despliegues | Sí |
| `APP_URL` | `https://previene.radestudio.org` (en producción solo se atiende ese host; los demás reciben 400) | No |
| `DB_CONNECTION` | `postgres` (ya es el valor de la imagen) | No |
| `DATABASE_URL` | URL interna del recurso PostgreSQL | Sí |
| `DEMO_CLAVE_PLANEACION` | Contraseña de `planeacion@previene.test` | Sí |
| `DEMO_CLAVE_CAMPO` | Contraseña de `campo@previene.test` | Sí |
| `DEMO_CLAVE_PUBLICO` | Contraseña de `publico@previene.test` | Sí |
| `CLAVE_VISITA_SECRETO` | 64 caracteres aleatorios. Firma la clave de la visita que reciben las familias; **estable**: si cambia, las claves entregadas dejan de servir | Sí |
| `TRUSTED_PROXIES` | Redes del proxy de Coolify separadas por coma, por ejemplo `10.0.0.0/8,172.16.0.0/12`, para que el límite de intentos use la IP real del visitante | No |
| `PANEL_CARGAS` | Carpeta de las cargas de datos dentro del volumen, `/app/storage/app/cargas` (cuando se una la carga de datos) | No |
| `TELNYX_API_KEY` | API key de Telnyx (avisos por SMS, ver `docs/avisos-sms.md`) | Sí |
| `TELNYX_FROM` | Número comprado en Telnyx con SMS, en E.164 (`+57…` o `+1…`) | No |
| `TELNYX_PERFIL` | Id del perfil de mensajería «hkton-rade» (opcional) | No |
| `TELNYX_DESTINOS_PRUEBA` | 1 a 3 celulares del equipo en E.164, separados por coma. **Los únicos que reciben SMS reales** | Sí |
| `TELNYX_PUBLIC_KEY` | Llave pública de Telnyx (base64) para verificar la firma del webhook (opcional) | No |
| `AVISOS_AUTOMATICOS` | `true` (por defecto) o `false`: la revisión de cada hora de Condición de hoy | No |
| `QVAC_URL` | Base de la API del servidor de IA del reto, termina en `/v1` (segunda opinión, ver `docs/arquitectura-ia.md`) | No |
| `QVAC_API_KEY` | Token del servidor de IA. Sin esta o sin `QVAC_URL`, la IA aparece como no disponible | Sí |
| `QVAC_MODELO` | Modelo a usar (opcional; si falta, el primero de `GET /v1/models`) | No |
| `QVAC_ORIGEN` | Texto que ve Planeación junto al modelo (por defecto «Servidor QVAC») | No |
| `DEMO_REINICIO` | `true` solo para ensayar la demostración: habilita `POST /api/demo/reinicio` (Planeación), que borra todos los planes. Sin ella, `false` o vacía, la ruta da 404 | No |

Las tres `DEMO_CLAVE_*` son obligatorias: en producción el seeder rechaza la clave por defecto `password` y el contenedor no arranca. Cambiarlas y volver a desplegar actualiza las contraseñas.

Sin `TELNYX_API_KEY`, `TELNYX_FROM` o `TELNYX_DESTINOS_PRUEBA`, los avisos quedan en «modo registro»: se anotan pero no sale ningún SMS. La revisión automática corre cada hora dentro del mismo proceso de la app (no necesita cron). Las llaves de correo (Resend) se agregan como secretas cuando esa función esté en `main`.

## Cuidado

- La clave de la visita de cada vivienda se firma con `CLAVE_VISITA_SECRETO` (o, si no está definida, con una llave derivada de `APP_KEY`): si cambias ese secreto, todas las claves entregadas a las familias dejan de valer. Rotar `APP_KEY` cierra las sesiones.
- Al arrancar, el seeder vuelve a poner las contraseñas de los usuarios de demostración según `DEMO_CLAVE_*`; si faltan en producción, el contenedor no arranca.
- Nunca pongas secretos en el repositorio ni en el `Dockerfile`; solo en Coolify.
- El mapa base (teselas, estilo y fuentes) lo descarga el navegador de cada usuario desde OpenFreeMap (`tiles.openfreemap.org`), así que ese servicio ve la zona del mapa que se está mirando. Si eso no es aceptable, la opción es alojar las teselas en un servidor propio y apuntar `ESTILO` de `app/resources/js/components/panel/MapaBase.tsx` a él. Si OpenFreeMap no responde en ~6 s, el mapa sigue mostrando zonas y viviendas sobre un fondo liso.
