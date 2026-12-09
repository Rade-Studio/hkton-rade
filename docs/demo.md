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
- **Historial guardado:** lo que la app ya consultó a Open-Meteo y guardó (los últimos 30 días, hora a hora), para repetir lo que pasó;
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

## 4. Qué existe hoy y qué falta (honesto)

| Pieza | Estado |
|---|---|
| Motor de riesgo (`crates/riesgo`): limpieza, puntaje, explicación | **Hecho y probado** |
| Motor de clima (`crates/clima`): condición de hoy, escenarios, fuentes | **Hecho y probado** (PR #4, con revisión nativa aprobada) |
| Reglas del plan y presupuesto | Simuladas en el diseño; **faltan en el motor** |
| Diseño de todas las pantallas (lienzo) | **Hecho**: es la maqueta navegable, no la app |
| **App real** (Laravel Rust + React + MapLibre) | **Falta casi todo**: hoy solo arranca y responde `/up` |
| Despliegue en Coolify | Imagen Docker probada; falta publicarla |

**Prioridad para mañana:** primero lo obligatorio en la app real:

1. Mapa con puntos y explicación.
2. Lista con filtros.
3. Plan con meta.
4. Indicadores.
5. Dos roles.
6. URL pública.

Después Condición de hoy y Escenarios. Si no alcanza, el lienzo sirve como respaldo visual en el pitch.

## 5. Guion de la demo (5 minutos)

| Minuto | Pantalla | Qué se hace | Qué se dice |
|---|---|---|---|
| 0:00 | Calidad de datos | Mostrar las tarjetas | «Corregimos los 5 errores anunciados y encontramos 7 viviendas cuya amenaza no coincide con su polígono, que nadie había anunciado» |
| 0:40 | Mapa | Clic en la vivienda #1 | «83,7 puntos, crítico. Cada número se explica: 8 personas, amenaza alta, a 61 m del cauce, mal estado estructural» |
| 1:30 | Plan por zona | Arrastrar la cortina | «Hoy hay 115 viviendas críticas y 672 personas. Con el plan quedan 0 (13 si las obras rinden menos de lo previsto). Primero las zonas con más críticos: ZI-04 y ZI-07» |
| 2:10 | Plan por zona | Mover el presupuesto | «Con lo que la alcaldía tenga, esto es lo que se logra: cuántos críticos y cuántos niños salen de riesgo» |
| 2:50 | Escenarios, entrada Estaciones propias | Ir al 20 de septiembre, 13:00 | «Con la lluvia de nuestras estaciones, ZI-06 y ZI-07 pasan su umbral: alerta y mensaje a 118 hogares que aceptaron recibirlo» |
| 3:10 | Escenarios, entrada Pronóstico 72 h | Pulsar ▶ | «Y esto es lo que viene: hora a hora, qué zonas pasarían a Atención o Alerta en los próximos 3 días» |
| 3:30 | Escenarios, entrada Lo escribo yo | «60 mm en ZD-01» | «¿Y si mañana caen 60 mm en Alto Bonito? Alerta: 70 viviendas y 360 personas» |
| 4:00 | Condición de hoy y Fuentes | Apagar Open-Meteo | «Esto es el clima real de hoy (Open-Meteo y NASA). Cada dato dice de dónde sale, y si una fuente falla, la app sigue y lo avisa» |
| 4:30 | Ciudadanía · Mi vivienda | Ficha de la familia | «La familia ve su riesgo y qué hacer. Lo público nunca muestra hogares» |

## 6. Qué nos hace distintos

| Novedad | Por qué le importa al jurado |
|---|---|
| **Datos vivos con procedencia:** Open-Meteo y NASA POWER, cada dato con su fuente y hora, e interruptores para encender o apagar cada fuente | La mayoría usará solo los archivos. Responde a interoperabilidad (10 %) y viabilidad (15 %): cero costo de licencias, y la fuente se puede instalar en el servidor de la entidad |
| **Umbral calculado con los datos del propio reto:** la alerta de ladera empieza en 45 mm porque es la menor lluvia con la que hubo un deslizamiento registrado | El modelo se justifica con evidencia, no con un número inventado (calidad técnica, 25 %) |
| **Simulador «¿qué pasaría si?»** con la misma regla para estaciones propias, historial guardado, pronóstico de 72 h o escenario a mano | Pasa de mostrar datos a ayudar a decidir. Sirve para simulacros |
| **Explicación por vivienda:** cuántos puntos aporta cada variable | Explicabilidad, que el reto exige |
| **7 errores no anunciados** detectados por geometría | Calidad de datos más allá de lo pedido |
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
