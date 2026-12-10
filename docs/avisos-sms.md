# Avisos por SMS (Telnyx)

Planeación envía un aviso desde **Condición de hoy** (tarjeta de la zona elegida) o **Escenarios** (filas en Atención o Alerta), y la app revisa sola Condición de hoy cada hora.

- El aviso se calcula para los hogares de la zona que aceptaron notificaciones (`acepta_notificaciones = True`), pero **el SMS real solo va a los celulares de prueba del equipo** (`TELNYX_DESTINOS_PRUEBA`). Los teléfonos del sample son ficticios y nunca se usan.
- Texto corto, sin tildes problemáticas (GSM-7) y sin datos personales, por ejemplo: `Previene ALERTA: Inundacion Puerto Nuevo (ZI-06). Alejese de cauces y suba a zona alta. Prueba: llegaria a N hogares.`
- Cada aviso queda en la tabla `avisos` (zona, nivel, origen, motivo, hogares, celulares de prueba, estado, quién lo envió) y cada SMS en `aviso_envios` (celular enmascarado `***0001`, id de Telnyx o error).
- Sin clave, número o celulares de prueba: **modo registro**. El aviso se anota con estado `registro` y no sale nada.

## Telnyx, paso a paso

1. **Número**: Numbers → Search & Buy → compra un número con **SMS** (Colombia no respeta remitentes alfanuméricos; un número largo sí sirve).
2. **Perfil**: Messaging → Messaging Profiles → «hkton-rade» → asígnale el número. Copia el **Profile ID** (opcional, `TELNYX_PERFIL`).
3. **Destinos**: en el perfil, Outbound → **Allowed Destinations** → agrega **Colombia (+57)**.
4. **Cuenta**: verificación **Level 2**. Las cuentas Level 1 no envían a destinos internacionales y tienen tope de 50 mensajes al día.
5. **API key**: Account Settings → Keys & Credentials → API Keys → crea una (`TELNYX_API_KEY`).
6. **Webhook (opcional)**: en el perfil, Inbound → Webhook URL `https://previene.radestudio.org/api/telnyx/webhook`. Copia la **Public Key** (Keys & Credentials → Public Key) a `TELNYX_PUBLIC_KEY` para que la app verifique la firma (y rechace firmas de más de 5 minutos). **Con Telnyx configurado y sin `TELNYX_PUBLIC_KEY`, la app rechaza todos los webhooks (401)**; solo en modo registro los acepta sin firma, y únicamente para ids de mensajes que ella misma envió. Cada rechazo por falta de llave deja una advertencia en el log (sin el cuerpo).

## Coolify

Agrega en la app (las secretas como secretas): `TELNYX_API_KEY`, `TELNYX_FROM` (E.164), `TELNYX_PERFIL`, `TELNYX_DESTINOS_PRUEBA` (`+573001112233,+573004445566`), `TELNYX_PUBLIC_KEY` y, si se quiere apagar lo automático, `AVISOS_AUTOMATICOS=false`. Vuelve a desplegar.

## Aviso automático

- Corre cada hora como un *tick* dentro del mismo proceso que sirve la app (el `CMD` del Dockerfile); no hace falta cron ni `schedule:run`. La primera revisión es unos 90 segundos después de arrancar (así un redespliegue no la aplaza una hora) y luego cada hora.
- Toma Condición de hoy tal como la muestra la pestaña (Open-Meteo y NASA POWER encendidas) y manda un aviso por cada zona en **Alerta**.
- No repite: ninguna zona recibe otro aviso automático del mismo nivel antes de 12 horas. Solo cuenta un aviso que llegó a algún celular (estado `enviado`): uno con error o en modo registro no frena el intento de la hora siguiente.
- Menos SMS duplicados: si Telnyx no alcanzó a responder (timeout) o respondió 2xx con un cuerpo ilegible, el SMS queda `incierto` porque pudo haberlo aceptado, y el reintento no vuelve a ese celular (queda una advertencia en el log si no queda ningún otro). Un fallo al conectar (DNS, TLS, conexión rechazada) y cualquier rechazo con código de Telnyx, incluido un 5xx, quedan como `error` y se reintentan la hora siguiente; si Telnyx había aceptado ese mensaje igual, puede llegar duplicado. Preferimos un duplicado a perder una alerta. (La clave de idempotencia que la app manda a Telnyx cambia en cada envío; el framework no deja fijarla, por eso el control va en la base.)
- En modo registro anota a lo sumo un aviso por zona y nivel cada 12 horas; esas filas no frenan los envíos reales cuando Telnyx queda configurado.
- Si una zona falla (por ejemplo, un error de base de datos), se anota en el log y la revisión sigue con las demás. Si fallan todas, la revisión termina con error para que quede registrada como fallida.
- La app no consulta el clima en vivo: Condición de hoy sale de los archivos `condicion-*.json` que genera el CLI `clima` (en la imagen, `PANEL_CLIMA`). Mientras esos archivos no cambien, el nivel de cada zona tampoco cambia.

## Cómo probar

1. Entra como Planeación → Condición de hoy → elige una zona → **Enviar aviso**. El aviso lleva el nivel y el motivo que muestra la pestaña con las fuentes encendidas en ese momento, y la app lo valida contra esa misma variante. La confirmación dice «llegaría a N hogares que aceptaron · se envía a M celulares de prueba» (o «modo registro»; si no pudo consultar la configuración, lo dice y lo vuelve a intentar al abrir de nuevo).
2. Confirma: el resultado muestra cuántos SMS salieron y el error de Telnyx si alguno falló.
3. `GET /api/avisos` (con sesión de Planeación) lista los últimos 30 avisos con el estado de cada SMS.
4. Pruebas automáticas (con Telnyx falso, nunca la API real): `DB_CONNECTION=sqlite cargo test --test avisos` dentro de `app/`.
