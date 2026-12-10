# Qué estamos haciendo y cómo se muestra (léelo antes del pitch)

## 1. La pregunta del reto

> «¿Qué zonas atiendo primero, con qué medida y por qué?» y «¿Cuántos inmuebles críticos bajarían de nivel si se ejecuta el plan?»

Todo lo que construimos responde una de esas dos preguntas, o ayuda a responderlas mejor.

## 2. Dos tipos de datos, dos preguntas distintas

| | **Datos del reto** (archivos del organizador) | **Datos de las APIs** (Open-Meteo y NASA POWER) |
|---|---|---|
| Qué son | Quién vive dónde: 910 viviendas, 1.220 hogares, 14 zonas de amenaza, emergencias pasadas | Cómo está el clima: lluvia, humedad del suelo, temperatura, viento, hoy y los próximos 7 días |
| Pregunta que responden | **¿Dónde está el riesgo y qué hacemos?** | **¿Hay que avisar hoy?** |
| Cada cuánto cambian | Casi nunca (una visita técnica, un censo) | Cada hora |
| Para qué los usamos | Puntaje de riesgo de cada vivienda, plan por zona, meta de reducción | Condición de hoy (ladera saturada, incendio) y alertas |
| En la nota | **Lo obligatorio** (Impacto 25 %, Calidad 25 %, Plan 15 %) | **Bonus** (alerta por lluvia, interfaz) e innovación |

**Comparación para el jurado:** los datos del reto son la radiografía del barrio y las APIs son el pronóstico del tiempo. Una lluvia no vuelve más frágil una casa, así que el puntaje y el plan no cambian con el clima. Lo que cambia es si hoy hay que avisar a la gente.

**Dónde se juntan:** en **Escenarios** («¿qué pasaría si?»). Es una sola regla de alerta, y el clima de entrada se elige:

- **Estaciones propias:** la lluvia de los pluviómetros que la entidad sube en «Cargar datos» (las 4 estaciones de septiembre 2026 son el primer juego), hora a hora con ▶ y deslizador;
- **Historial guardado:** lo que se consultó a Open-Meteo y quedó guardado (los últimos 30 días, hora a hora), para repetir lo que pasó;
- **Pronóstico 72 h:** el pronóstico de Open-Meteo de las próximas 72 horas, hora a hora: en cada hora se ve qué zonas pasarían a Atención o Alerta y cuándo (se desactiva si Open-Meteo está apagada; NASA POWER aporta el mes seco);
- **Lo escribo yo:** un escenario escrito a mano, por ejemplo «60 mm en 24 h en ZD-01».

## 3. El proceso completo

```
DATOS DEL RETO ─▶ 1 Limpiar ─▶ 2 Puntaje por vivienda ─▶ 3 Plan por zona ─▶ 4 Meta y presupuesto
 (archivos)        (11 errores)    (0-100 + por qué)        (medida y orden)    (cuántos críticos bajan)
                                                                                  │  OBLIGATORIO
───────────────────────────────────────────────────────────────────────────────── ┼ ───────────
APIs DE CLIMA ─▶ 5 Condición de hoy ─▶ 6 Escenarios ─▶ 7 Avisos (correo / SMS)     │  BONUS
 (cada hora)      (ladera, incendio)    (¿y si llueve?)   solo hogares que aceptaron
```

## 4. Qué existe hoy y qué falta

Comprobado contra el código de este repositorio. Las pantallas se nombran por lo que hacen; su diseño está cambiando.

**Funciona hoy**

- **Motor de riesgo** (`crates/riesgo`): limpieza del sample, puntaje 0–100 con nivel, explicación por variable, plan por zona con medida, orden, regla y costo, y meta de reducción. Genera `salidas/` y la app lo llama en memoria. Detalle en [crates/riesgo/README.md](../crates/riesgo/README.md).
- **Motor de clima** (`crates/clima`): condición de hoy por zona y escenarios con la misma regla. Ver [integracion-clima.md](integracion-clima.md).
- **Tres roles con sesión:** Planeación ve todo, Campo hace las visitas y el público solo ve agregados.
- **Panel de Planeación:** mapa con viviendas por nivel y su explicación, plan por zona con presupuesto y meta, condición de hoy, escenarios (estaciones propias, historial guardado, pronóstico 72 h y escrito a mano), fuentes, calidad de datos y carga de datos.
- **Carga de datos con versiones:** subir archivos, revisar la limpieza, publicar y volver a una versión anterior sin reiniciar. Ver [carga-de-datos.md](carga-de-datos.md).
- **Avisos por SMS (Telnyx):** manuales desde condición de hoy o escenarios, y automáticos cada hora para las zonas en alerta. Se calculan para los hogares que aceptaron; el SMS real solo llega a los celulares de prueba del equipo. Ver [avisos-sms.md](avisos-sms.md).
- **Visitas de campo:** el formulario se guarda en el servidor, con validación y límite de guardados. Las fotos no se guardan. Ver [visitas-de-campo.md](visitas-de-campo.md).
- **Mi vivienda:** con su barrio, la familia ve el riesgo de su zona y qué hacer; con su dirección y la clave que le dejó la visita, ve el nivel y la medida de su casa, nunca datos de las personas. Incluye la ficha imprimible.
- **Vista pública:** solo agregados por zona o barrio.
- **Despliegue:** imagen Docker para Coolify. Ver [despliegue.md](despliegue.md).

**Falta o solo está previsto**

- **Avisos por correo (Resend):** no hay código; solo existe el SMS.
- **Consulta del clima en vivo desde la app:** la condición de hoy sale de los archivos que genera el CLI de clima; mientras no se regeneren, no cambia.
- **Fotos de la visita:** el formulario no las guarda.
- **Integración real con catastro, SISBÉN o POT:** fuera del alcance del reto; se describe cómo se haría.

## 5. Guion de la demo (5 minutos): la familia de la vivienda INM-00291

Seguimos a una sola familia de principio a fin. Los datos son sintéticos; no se dan nombres ni datos del jefe de hogar.

| Minuto | Qué se muestra | Qué se dice |
|---|---|---|
| 0:00 | Mapa de riesgo, vivienda INM-00291 | «Esta es la vivienda INM-00291, en Villa Paraíso, zona de inundación ZI-05. Viven 3 hogares: 8 personas, 3 de ellas menores de 5 años y un adulto mayor.» |
| 0:30 | Explicación del puntaje | «Tiene 83,7 puntos: crítica y primera de la lista. Cada número se explica: las 8 personas suman 36,6 puntos, la amenaza alta 30,4, estar a 61 m del cauce 21,1 y el mal estado de la casa 16,7. Y no depende de un ajuste fino: repetimos el cálculo 200 veces cambiando pesos y umbrales, y en las 200 sigue siendo crítica.» |
| 1:10 | Calidad de datos, zona ZI-05 | «Su ficha llegó limpia, pero su zona no: 8 viviendas caen también en el polígono de otra amenaza y 3 se construyeron en 2026. La limpieza no las borra, las marca para revisar.» |
| 1:40 | Plan por zona y presupuesto | «ZI-05 es la primera zona del plan. La regla: canalizar 2.132 m de cauce y reubicar 6 viviendas críticas en sitio no mitigable, entre ellas esta. Cuesta unos 39.300 millones de pesos.» |
| 2:20 | Escenarios, entrada Estaciones propias, 12 de septiembre de 2026, 13:00 | «El 12 de septiembre la estación de su sector midió 31,9 mm en una hora. El umbral de ZI-05 es 20 mm: la zona pasa a Alerta.» |
| 2:50 | Enviar aviso desde la fila de ZI-05 | «El aviso llegaría a 101 de los 125 hogares de la zona, los que aceptaron recibirlo; dos de los tres hogares de esta casa están entre ellos. En la demo, el SMS real solo llega a los celulares de prueba del equipo.» |
| 3:20 | Visitas de campo, guardar la visita de INM-00291 | «Después del aviso, Campo visita la casa y guarda lo que encontró. Queda registrado quién la hizo y cuándo, y la familia recibe una clave.» |
| 3:50 | Mi vivienda y ficha imprimible | «Con su dirección y esa clave, la familia ve su nivel y la medida, reubicar, sin datos de las personas. Y puede imprimir su ficha con qué hacer.» |
| 4:15 | Vista pública | «Quien no tiene clave ve solo agregados: las 85 viviendas de ZI-05 y qué parte está en riesgo alto o crítico, con qué hacer. Nunca un hogar.» |
| 4:35 | Plan, meta de reducción | «Si el plan se ejecuta, esta casa pasa de 83,7 a bajo, y ZI-05 queda sin viviendas críticas. En todo el territorio, las críticas bajan de 88 a 2. Así respondemos: qué zona primero, con qué medida y por qué, y cuántos críticos bajan.» |

## 6. Qué nos hace distintos

| Novedad | Por qué le importa al jurado |
|---|---|
| **Datos vivos con procedencia:** Open-Meteo y NASA POWER, cada dato con su fuente y hora, e interruptores para encender o apagar cada fuente | La mayoría usará solo los archivos. Responde a interoperabilidad (10 %) y viabilidad (15 %): cero costo de licencias, y la fuente se puede instalar en el servidor de la entidad |
| **Umbral calculado con los datos del propio reto:** la alerta de ladera empieza en 45 mm porque es la menor lluvia con la que hubo un deslizamiento registrado | El modelo se justifica con evidencia, no con un número inventado (calidad técnica, 25 %) |
| **Simulador «¿qué pasaría si?»** con la misma regla para estaciones propias, historial guardado, pronóstico de 72 h o escenario a mano | Pasa de mostrar datos a ayudar a decidir. Sirve para simulacros |
| **Explicación por vivienda:** cuántos puntos aporta cada variable | Explicabilidad, que el reto exige |
| **26 viviendas con errores no anunciados** detectados por geometría: 7 con una amenaza distinta de la de su polígono y 19 dentro del polígono de otra amenaza | Calidad de datos más allá de lo pedido |
| **Sabemos cuánto aguanta el resultado:** 200 corridas que cambian pesos, umbrales y datos rellenados. De las 88 viviendas críticas, 68 siguen críticas en al menos el 90 % de las corridas y ninguna baja de alto | Solidez del modelo (calidad técnica, 25 %): el ranking no depende de un peso elegido a mano. Detalle en [crates/riesgo/README.md](../crates/riesgo/README.md) |
| **Presupuesto → meta:** «con X pesos, Y críticos y Z niños salen de riesgo» | Responde la segunda pregunta del reto en lenguaje de alcalde |
| **Tres usuarios:** planeación, funcionario de campo (visita desde el celular) y familia (ficha) | El reto los nombra a los tres; la mayoría hará solo el primero |
| **Laravel Rust** (salió el 1 de diciembre de 2026): un solo archivo ejecutable con el motor adentro | Tecnología nueva, que el reto valora, y operación barata con un equipo pequeño |

## 6.1 Cómo encaja en la ley y en lo que ya existe

Detalle y fuentes en [investigacion-contexto.md](investigacion-contexto.md).

**Frase para el jurado:** «La Ley 1523 pide prevenir, pero en la práctica las alcaldías actúan después de la lluvia: inspeccionan cuando ya hubo un derrumbe y guardan fichas en PDF sin ubicar. Territorio Previene hace el cruce que hoy no existe, entre amenaza, estado de la vivienda y vulnerabilidad del hogar, antes del evento.»

| Proceso de la Ley 1523 | Qué muestra la app |
|---|---|
| Conocimiento del riesgo | Mapa, puntaje explicable y calidad de datos |
| Reducción del riesgo | Plan por zona con medida, orden, costo y meta |
| Manejo de desastres (preparación) | Condición de hoy, Escenarios y avisos con consentimiento |

**Argumentos del propio dataset:**

- Las 41 construcciones de 2026 en zonas de amenaza muestran que la expansión informal va más rápido que el control urbano.
- Por eso «vigilar y controlar ocupación» acompaña a «reubicar»: evita que el lote liberado se vuelva a ocupar.

**Lugar entre los sistemas existentes:**

- UNGRD (SNIGRD), IDEAM, SGC, POT, Catastro y SISBÉN tienen la información, pero cada uno por separado y a otra escala.
- La app es una capa liviana que los une: GeoJSON para las amenazas, API REST con roles para predios y hogares, y APIs de clima abiertas.
- Respeta la Ley 1581: lo público solo muestra agregados por zona.

## 7. Preguntas difíciles que pueden hacer

- **«¿El clima cambia el puntaje?»** No. El puntaje mide qué tan expuesta y frágil es la vivienda; el clima dice si hoy hay que avisar. Mezclarlos haría que el plan cambiara cada día.
- **«¿Qué tan preciso es el pronóstico?»** Es por sector de unos 10 km, no por calle. Por eso las estaciones locales del reto siguen siendo la medida principal, y la API anticipa.
- **«¿Y si se cae la API?»** La app sigue con la otra fuente o con los archivos, y dice qué no pudo calcular.
- **«¿Cuánto cuesta operarlo?»** Un servidor pequeño. Las APIs son gratuitas para uso no comercial, y Open-Meteo se puede instalar en el servidor propio.
- **«¿Privacidad?»** La vista pública solo muestra agregados por zona o barrio. Los mensajes van solo a hogares que aceptaron, y los teléfonos nunca salen del servidor.
- **«¿El modelo coincide con las emergencias pasadas?»** No lo presentamos como validación. Es un hallazgo: detectamos zonas donde el historial contradice el mapa de amenaza y recomendamos revisarlas. Comparamos, por zona, la amenaza sin el historial con el daño registrado por inmueble (viviendas afectadas más tres veces las destruidas). En las 14 zonas la correlación es −0,52 (−0,48 sin el evento EVT-0133); en inundación es −0,46 y en deslizamiento +0,27. Las dos zonas de incendio tienen la amenaza calculada más baja y el daño por inmueble más alto. Con tan pocas zonas ninguna cifra prueba una relación, y el historial pesa 0,15 de la amenaza.

  | Zona | Amenaza sin historial | Daño por inmueble |
  |---|---|---|
  | ZF-02 | 0,59 | 2,8 (2,3 sin EVT-0133) |
  | ZF-01 | 0,67 | 2,4 |
  | ZI-06 | 0,79 | 2,1 |
  | ZI-03 | 0,80 | 0,5 |
