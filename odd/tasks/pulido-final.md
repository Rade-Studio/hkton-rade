# pulido-final: cerrar los pendientes no bloqueantes de las revisiones

Los pendientes que dejaron las revisiones nativas aprobadas de los PR #4, #12, #20, #21, #24, #26, #27 y #28. El líder pidió hacerlos todos antes de la entrega.

## Specs

- **S1** «si, necesito que hagas todo. Ya llegaron los mensajes de prueba correctamente» (respuesta a: «Queda un pendiente menor de la revisión… Si quieres, lo corrijo ahora»).
- **S2** Reglas que no cambian:
  - Privacidad del reto (AGENTS.md): lo público solo agregados y sin oráculo del registro.
  - SMS reales solo a los teléfonos de prueba.
  - La app no reimplementa el modelo.
  - El diseño aprobado no cambia salvo lo que corrige cada tarea.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S1, S2 | Mi vivienda (PR #28):<br>- El constructor conserva «Sur/Norte/Este» al final y la letra de la placa (28-12A).<br>- Pegar una dirección parcial no reinicia la vía elegida.<br>- «#» en teclados virtuales.<br>- Pruebas del constructor en el cliente.<br>- Prueba de barrio + dirección + clave.<br>- Guarda si `zonas_del_barrio` queda vacío. | PR (fix/pulido-vivienda) |
| T2 | S1, S2 | Avisos (PR #24/#26):<br>- Sin SMS duplicados si Telnyx aceptó pero la respuesta falló (idempotencia por aviso y destino).<br>- El modo registro no acumula una fila por hora por zona.<br>- El mensaje del 422 guía bien.<br>- La tarea reporta error si fallan todas las zonas.<br>- El webhook rechazado por falta de llave queda en el log. | PR #33 |
| T3 | S1, S2 | Clima (PR #4/#12):<br>- `dias_secos` sin pánico con serie vacía.<br>- `escenario api` sin datos avisa y no termina en 0.<br>- Los crudos viejos se marcan o se borran.<br>- NASA no es todo o nada.<br>- Pruebas de la CLI con `required-features = ["red"]`.<br>- Escenarios: error o carga visibles (no ceros), el resultado manual que quedó viejo se marca, «cuándo» muestra la primera hora, fecha vacía sin «Invalid Date». | fix/pulido-clima |
| T4 | S1, S2 | Cargar datos (PR #20/#21):<br>- Dos cargas simultáneas no se pisan: la limpieza va dentro del candado y tolera NotFound.<br>- Se comparan rutas canónicas al borrar.<br>- El error de limpieza no tapa el error original.<br>- La página de visita (PR #27): comentario viejo, constantes con nombre, botones a todo el ancho en celular como el lienzo, `data-acc` duplicado. | PR #32 |

## Log

- **L1** Pedido del líder (2026-12-10): «si, necesito que hagas todo. Ya llegaron los mensajes de prueba correctamente».
- **L2** Prueba real de SMS: aviso manual de ZI-05 enviado y entregado a los 2 celulares de prueba (webhook firmado).
- **L3** T3 verificado: 39 pruebas de clima (32 sin la feature red), app en verde. RED: pánico de dias_secos y CLI api sin datos con salida 0. RDD: riesgo medio, revisión no requerida.
- **L4** Cierre de T1, T2 y T4. Revisiones nativas aprobadas:
  - T4: review-d930ff9a063aad01 y review-9b8183239f6d8fba. Ante una ruta que no se puede resolver, se conserva la carpeta.
  - T2: review-57e1d4b8ec3a8ce0 y review-afd995c37b8c1295. «Incierto» solo para timeout o 2xx ilegible.
  - T1: review-b91b980c15798649. 92 pruebas Rust y 23 del cliente (`npm test`).
- **L5** Casos de borde que quedan anotados, sin otra ronda:
  - Un timeout de conexión se trata como «incierto».
  - Un corte de conexión a mitad del envío se reintenta.
  - Pegar una dirección parcial conserva la letra del cruce y la placa anteriores.
  - Al escribir, el «-» al final de la placa se pierde.
  - El texto después de la placa (apartamento, ciudad) se pega a la placa.
