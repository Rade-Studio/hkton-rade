# Entregable 5. Pitch con demostración en vivo

## Elevator pitch

**Jiala: anticipar para proteger.** Riesgo por zona, plan con presupuesto y aviso a cada vecino.

Una oficina de planeación con poco presupuesto tiene que decidir qué zona proteger primero y explicarlo. Jiala clasifica cada inmueble con un puntaje de riesgo explicable, compara tres estrategias con el mismo monto, deja que una persona apruebe el plan y lo comunica a la comunidad con boletines y avisos por SMS. La IA, servida con QVAC, critica la decisión antes de aprobarla y redacta los textos; toda cifra sale del motor y nada se publica sin revisión.

## Estructura del pitch (5 minutos)

| Tiempo | Qué se dice | Qué se muestra |
|---|---|---|
| 0:00 – 0:40 | El problema: las alcaldías actúan después de la lluvia y no pueden defender por qué una zona va antes que otra. | Mapa de riesgo: 910 inmuebles, 88 en nivel crítico. |
| 0:40 – 1:30 | Por qué una vivienda es crítica: amenaza del sitio, estado de la vivienda y quiénes viven ahí. | Hoja Prioridad y la explicación del inmueble INM-00291. |
| 1:30 – 2:40 | Decidir con presupuesto: con 45.000 M, «Más críticos primero» lleva los críticos de 88 a 58; «Mejor costo-beneficio», de 88 a 50. | Hoja Plan, parte «Planear», y la segunda opinión de la IA con su evidencia. |
| 2:40 – 3:30 | Aprobar y seguir la ejecución: varios planes, cada uno con las zonas que faltan; solo Campo verifica. | «Planes aprobados», con el acordeón de planes. |
| 3:30 – 4:20 | Explicarlo a la comunidad: boletín por zona revisado por Planeación y aviso por SMS en vivo. | Boletín publicado en el sitio público y SMS en el celular. |
| 4:20 – 5:00 | Cierre: datos propios, IA en infraestructura propia, privacidad por diseño y lo que sigue. | Sitio público en el celular. |

## Guion

Texto completo para una sola voz, con las marcas de tiempo.

### 0:00 · La escena

Cuando llueve fuerte en Barranquilla y el arroyo empieza a subir, algunos corren. Otros no pueden.

Una encuesta de la ONU a casi 6.000 personas con discapacidad les preguntó si podrían salir de inmediato sin dificultad. Solo una de cada cinco dijo que sí.

Y casi nunca nadie decidió pensando en ellas.

### 0:40 · La familia y la decisión

Conozcan a una familia de los datos del reto. Viven en Villa Paraíso, a 61 metros del cauce por donde baja el agua cuando llueve fuerte. Tres hogares en una misma casa: ocho personas, tres de ellas niños pequeños, y un adulto mayor.

Su casa es una de las 88 en peligro grave de este territorio. En esas 88 viven 711 personas.

La ley dice que hay que prevenir, pero casi siempre se actúa después de la lluvia. Y este año ya hay 41 construcciones nuevas en zonas de peligro.

Además, el dinero nunca alcanza para todos a la vez: llega por partes. Entonces la alcaldía se hace una pregunta muy dura: ¿a quién ayudo primero? Y esta familia se hace otra más dura todavía: ¿por qué ellos, o por qué no ellos?

Jiala existe para responder esas dos preguntas.

### 1:30 · Lo que hace Jiala

**Jiala ve.** Esta es la casa de la familia. Jiala la pone de primera en la lista y explica por qué, con palabras sencillas: quiénes viven ahí, qué tan cerca está del agua y cómo está la casa.

**Jiala ayuda a decidir.** Imaginemos que la alcaldía tiene 45.000 millones. Con el mismo dinero hay caminos distintos: uno protege a 236 personas y otro a 292. Y hay uno que pone primero a los niños, a los mayores y a las personas con discapacidad. La decisión sigue siendo de la alcaldía, pero ahora decide viendo todo.

**Jiala cuestiona.** Antes de firmar, una inteligencia artificial de QVAC revisa la decisión y dice dónde puede estar fallando. Y no inventa números: los números salen del cálculo.

**Jiala comprueba.** Aprobar no es lo mismo que cumplir. Una zona solo cuenta como protegida cuando alguien va a la calle y lo verifica.

**Jiala avisa.** Y la familia se entera: qué decidió la alcaldía y qué hacer mientras tanto, con consejos de la UNGRD y la Cruz Roja, revisados por una persona.

### 3:30 · El final

Y al final, la casa de esta familia pasa de peligro grave a riesgo bajo. En todo el territorio, de 88 viviendas en peligro grave quedan 2.

Se puede confiar en esto: lo probamos 200 veces cambiando los supuestos y ninguna de esas 88 casas baja de nivel alto. Los datos son de prueba; lo que ven es cómo funciona. Y lo que se publica para todos nunca muestra una casa, solo cifras de la zona, como manda la Ley 1581.

### 4:10 · Lo que sigue y el cierre

Lo que vieron ya funciona. Con datos reales sería una carga nueva, no rehacer nada.

El siguiente paso es un piloto en una localidad de Barranquilla, con el catastro, los estudios de amenaza y las visitas de campo, calibrando el puntaje con las emergencias que ya ocurrieron. Después, toda la ciudad: estaciones de lluvia propias, avisos automáticos y cada obra seguida hasta su entrega, con evidencia. Y la inteligencia artificial en equipos de la propia alcaldía, para que la información de sus habitantes nunca salga de ahí.

Es un mismo esquema para cualquier decisión pública con poco presupuesto: un cálculo que se puede auditar, una decisión con responsable y una comunicación verificada.

**Jiala. Anticipar para proteger.** Gracias.

## Material de apoyo

- Guion detallado de la demo y preguntas difíciles: [docs/demo.md](../demo.md).
- Aviso por SMS desde la terminal durante la demo: `previene-avisar ZI-05` (llega a los celulares de prueba del equipo).
- Reinicio de la demostración antes de presentar: `POST /api/demo/reinicio` ([docs/integracion.md](../integracion.md)).
