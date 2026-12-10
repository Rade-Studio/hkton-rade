# entregables-docs: documento de integración, README al día y guion del pitch

Rama `docs/entregables`, desde `main`. Solo documentación. Sale de revisar «Observaciones y mejoras Territorio Previene.md» (documento del equipo, fuera del repo) contra `main`.
Cierre en DoraHacks: jueves 10 de diciembre, 4:30 p. m.; se sugiere congelar a las 3:00 p. m.

## Specs

- **S1** Pedido del líder (2026-12-09): «revisa este documento con lo que dice y dime que podemos hacer o implementar o si ya no es necesario esta en descargas Observaciones y mejoras Territorio Previene.md». De lo propuesto eligió, entre otros: «integracion.md y README al día (recomendado)», «Guion del pitch como historia de una familia» y «Nota del historial contra amenaza».
- **S2** Documento de integración, `docs/integracion.md` (entregable 4). El reto lo define así: «Máximo 3 páginas: cómo se conectaría con los sistemas institucionales existentes (catastro, SISBÉN, POT, sistemas de atención de emergencias), formatos y estándares usados (GeoJSON, API REST, etc.), cómo se actualizarían los datos, cómo se conectarían los canales de notificación y cómo se protegen los datos personales».
  - Como se le presentó al líder: «Entregable 4 obligatorio, máximo 3 páginas, con el contrato de API real y codigo_predial como llave.»
  - El reto deja fuera de alcance la «integración real con sistemas institucionales»: el documento dice cómo se conectaría; no afirma que ya esté conectado.
  - La bitácora de acceso a datos de hogares va como control previsto, no como algo hecho.
  - Tope: 3 páginas. Como referencia, hasta unas 1.300 palabras, tablas incluidas.
- **S3** README al día:
  - quita «Día 1» y «Estructura prevista»;
  - no nombra archivos que no existen (`plan.csv`);
  - enlaza a `docs/integracion.md`;
  - describe lo que hay en `main`: carpetas, cómo se ejecuta, roles, salidas y dónde está cada entregable.
- **S4** La sección 4 de `docs/demo.md` («Qué existe hoy y qué falta») queda al día. Como se le presentó al líder: «También corrijo la sección vieja de docs/demo.md.»
- **S5** El contrato de API de `docs/arquitectura-y-equipo.md` queda al día con las rutas reales, o apunta a `docs/integracion.md`. Hoy describe rutas que no existen.
- **S6** Guion del pitch en `docs/demo.md`. Como se le presentó al líder: «Reescribo el guion de docs/demo.md para que siga a una familia de principio a fin. Solo texto; tú ajustas el tono.» El documento de observaciones lo llama «Pitch como historia de una sola familia».
- **S7** Nota del historial contra amenaza, en las preguntas difíciles de `docs/demo.md`. Como se le presentó al líder: «Un párrafo en la documentación con las cifras ya verificadas y el matiz por tipo de amenaza, presentado como hallazgo y no como validación.»
  - Recomendación del documento de observaciones: «no presentarlo como validación del modelo.» Y la forma de presentarlo: «detectamos zonas donde el historial contradice el mapa de amenaza y recomendamos revisarlas».
  - Cifras verificadas con las salidas del motor (2026-12-09). Amenaza sin historial: promedio por zona de (amenaza − 0,15 · historial) / 0,85. Daño: (viviendas afectadas + 3 × destruidas) / inmuebles de la zona.

    | Conjunto | Correlación de Pearson |
    |---|---|
    | Las 14 zonas | −0,52 |
    | Las 14 zonas sin el evento EVT-0133 | −0,48 |
    | Solo inundación (7 zonas) | −0,46 |
    | Solo deslizamiento (5 zonas) | +0,27 |

    | Zona | Amenaza sin historial | Daño por inmueble |
    |---|---|---|
    | ZF-02 | 0,59 | 2,8 (2,3 sin EVT-0133) |
    | ZF-01 | 0,67 | 2,4 |
    | ZI-06 | 0,79 | 2,1 |
    | ZI-03 | 0,80 | 0,5 |

  - Lectura: las dos zonas de incendio tienen la amenaza calculada más baja y el daño por inmueble más alto. Con tan pocas zonas ninguna cifra prueba una relación. El historial pesa 0,15 de la amenaza.
- **S8** Para todo: cada afirmación sobre lo que el sistema hace se comprueba contra el código o los documentos del repo; lo que no existe se escribe como previsto. Los datos externos llevan su fuente (regla del reto: «Cualquier dato externo debe citarse en la documentación»). Sin datos personales ni teléfonos. No se documentan pantallas del rediseño «Plancha» que aún no estén en `main`.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2, S3, S5, S8 | `docs/integracion.md` nuevo, `README.md` al día y contrato de API en `docs/arquitectura-y-equipo.md` | 6ef9762 |
| T2 | S4, S6, S7, S8 | `docs/demo.md`: estado al día, guion como historia de una familia y nota del historial en las preguntas difíciles | 75bd55d |

## Log

- **L1** (2026-12-09) «revisa este documento con lo que dice y dime que podemos hacer o implementar o si ya no es necesario esta en descargas Observaciones y mejoras Territorio Previene.md»
- **L2** Estado antes de empezar: no existe `docs/integracion.md`; `README.md:9` dice «Día 1» y `:17` nombra `plan.csv`; el contrato de `docs/arquitectura-y-equipo.md` (`/api/inmuebles`, `/api/plan`…) no coincide con las rutas reales de `app/src/routes/web.rs` y `api.rs`; `docs/demo.md` sección 4 dice que la app solo arranca; el guion recorre pantallas y la familia aparece al final.
- **L3** Sobre el reto 2 (QVAC y reportes vecinales), el líder respondió «Lo decido después»: no se documenta ni se promete en estos textos.
- **L4** (2026-12-10) T1: `docs/integracion.md` quedó en unas 1.300 palabras, con una tabla inicial que lleva de cada pregunta del reto a su sección y un contrato de 16 rutas tomado de `app/src/routes`. Va como previsto: código catastral para predios informales, cargas automáticas desde los sistemas, correo (no hay código), WhatsApp y otros canales, reenvío del aviso a la sala de crisis o al PMU, bitácora de acceso a datos de hogares y convenio para SISBÉN. `codigo_predial` falta en 380 de 915 filas del sample, todas de ocupación informal; ahí la llave es `id_inmueble`. En `docs/arquitectura-y-equipo.md` el contrato viejo se cambió por un enlace a esa sección y se corrigió el comando `cargo test -p riesgo`, que no funciona sin `--manifest-path`.
- **L5** (2026-12-10) T2: el guion sigue a la vivienda `INM-00291` (Villa Paraíso, ZI-05): 3 hogares y 8 personas, 83,7 puntos, primera de la prioridad, el plan la reubica y dos de sus tres hogares aceptaron avisos. Cada cifra del guion se comprobó contra `salidas/inmuebles.json`, `salidas/plan.json` y los CSV del sample. Quedaron como faltantes: correo, consulta del clima en vivo desde la app y fotos de la visita.
- **L6** Fuera de las dos tareas se corrigió una línea de `docs/carga-de-datos.md` que nombraba rutas que no existen. Siguen nombrando rutas que no están en `app/src/routes`: `docs/integracion-clima.md` (`/api/condicion`, `/api/fuentes`) y `docs/para-el-equipo.md` (el contrato del primer día). No se tocaron: son de otro trabajo.
