# Reto 2. «Sé tu propio Centro de Datos» (QVAC by Tether)

## 1. Problema

En Barranquilla, la gestión del riesgo de desastres llega, en la práctica, después del evento: la inspección técnica se hace tras la lluvia o el derrumbe. La información para prevenir existe, pero está repartida entre sistemas que no se cruzan: la amenaza en el POT y el Servicio Geológico Colombiano, los predios en Catastro, los hogares en el SISBÉN y las emergencias en la UNGRD. Jiala cruza esos datos por inmueble y propone a la Alcaldía qué zonas atender primero, con qué medida y con qué meta de reducción ([investigación de contexto](../investigacion-contexto.md)).

## 2. Uso de la IA local

La IA no calcula ni decide. Toda cifra sale del motor de riesgo, y toda decisión y publicación la aprueba una persona.

| Función | Qué hace el modelo |
|---|---|
| **Segunda opinión** | Antes de aprobar un presupuesto, consulta al motor mediante llamadas a herramientas y cuestiona la estrategia elegida. Devuelve un veredicto, hasta tres objeciones y una mejora, cada una con su evidencia |
| **Boletín por zona** | Redacta para la comunidad qué se decidió en cada zona y qué hacer mientras tanto. Planeación lo revisa, lo publica o lo retira |
| **Biblioteca de explicaciones** | Genera de antemano una explicación por cada combinación de amenaza, nivel y medida. Cada una se aprueba por separado, y «Mi vivienda» las muestra sin llamar al modelo |
| **Acta de la decisión** | Documento interno con las cifras de la decisión aprobada |

### Seis herramientas del motor disponibles para el modelo

`comparar_estrategias`, `robustez_de_zonas`, `calidad_de_datos`, `condicion_de_hoy`, `siguiente_zona` e `intervenciones_actuales`.

### Salvaguardas

- **Cifras:** el modelo solo escribe marcas (`{H1}`) que la aplicación reemplaza por el valor calculado por el motor. Un dígito escrito por el modelo invalida el texto.
- **Acciones de seguridad:** el modelo elige entre guías oficiales revisadas por una persona ([`app/data/guias.json`](../../app/data/guias.json)). El texto y la fuente los pone el código.
- **Privacidad:** al modelo solo llegan agregados por zona. Nunca recibe códigos de inmueble, direcciones, datos de hogares ni teléfonos. Una prueba automática revisa cada petición.
- **Continuidad:** si el modelo falla o no supera la verificación, una plantilla fija produce el texto. Sin las variables `QVAC_*` la aplicación funciona igual y la IA no aparece.

## 3. Inferencia con QVAC

- **Servidor:** la inferencia se ejecuta en el servidor de inferencia de QVAC que la organización pone a disposición de los equipos. La convocatoria lo permite cuando el equipo no dispone de cómputo propio para inferencia local.
- **Modelo:** Qwen3.8-27B-Q4_K_M, anunciado por el servidor como `qwen4-mtp`.
- **Interfaz:** API compatible con OpenAI (`/v1/chat/completions`), con llamadas a herramientas y respuesta en JSON con esquema.
- **Sin nubes de inferencia:** la aplicación no usa ninguna nube ni API de pago (OpenAI, Anthropic, OpenRouter u otras). La única salida de inferencia del código es `QVAC_URL`.

```
Navegador (Planeación) ──> Aplicación (Rust) ──> Servidor de inferencia QVAC
                              │  ▲                POST /v1/chat/completions
                              ▼  │
                        Motor de riesgo en memoria: responde a las herramientas
```

Ruta completa de datos e inferencia, límites y privacidad: [../arquitectura-ia.md](../arquitectura-ia.md).

## 4. Configuración

| Variable | Uso |
|---|---|
| `QVAC_URL` | Base de la API del servidor QVAC, terminada en `/v1` |
| `QVAC_API_KEY` | Token de acceso. Es secreto y solo viaja en el encabezado `Authorization` |
| `QVAC_MODELO` | Opcional. Si falta, se toma el primer modelo de texto que publique el servidor |
| `QVAC_ORIGEN` | Opcional. Texto que acompaña al modelo en la interfaz |

Pasos completos de despliegue: [../despliegue.md](../despliegue.md).

## 5. Demostración

1. Ingresar como Planeación y abrir la hoja Plan.
2. Encender el interruptor «IA».
3. Elegir una estrategia y un monto, y pulsar «Pedir segunda opinión».
4. La respuesta muestra las herramientas que consultó el modelo, el veredicto y las objeciones, con la evidencia del motor.

Requisitos y decisiones de la IA para la comunidad: [../requerimientos/reto2-ia-comunidad.md](../requerimientos/reto2-ia-comunidad.md).
