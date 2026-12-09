# Cargar datos sin reiniciar el servidor (guía para dev1)

La pantalla está en el lienzo: **Datos → Cargar datos**. Tiene tres pasos: subir los archivos, revisar la limpieza y publicar. Siempre se puede volver a la versión anterior.

## Cómo funciona por dentro

```
Subir (multipart) ─▶ storage/app/cargas/{n}/*.csv ─▶ riesgo::calcular(dir) ─▶ vista previa: calidad + qué cambia
                                                                                  │ «Publicar»
                                                                                  ▼
                                        estado en memoria (Arc<RwLock<Estado>>) se reemplaza ─▶ la API ya sirve lo nuevo
```

1. **Subir:** `POST /api/cargas` recibe los archivos y los guarda en `storage/app/cargas/{n}/`. Esa carpeta va en el volumen de Coolify. Los archivos opcionales que no lleguen se copian de la versión en uso.
2. **Revisar:** se llama a `riesgo::calcular(&dir, &Pesos::default())`, la misma función del CLI y del arranque. Tarda milisegundos con 910 viviendas. La respuesta trae:
   - `Calidad` (cada regla con su conteo e ids), que es lo que muestra Calidad de datos;
   - la comparación con la versión en uso: viviendas, críticas, personas y zonas.
   - Si `cargar` devuelve un error (falta un archivo obligatorio o una columna no coincide), se muestra como «error que impide publicar».
3. **Publicar:** `POST /api/cargas/{n}/publicar` hace dos cosas:
   - guarda la versión en la tabla `versiones_datos` (`v`, `fecha`, `origen`, `viviendas`, `criticas`, `activa`, `carpeta`);
   - reemplaza el estado en memoria que usan `/api/inmuebles`, `/api/plan`, `/api/indicadores` y `/api/calidad`.

   No se reinicia nada.
4. **Volver a una versión:** `POST /api/versiones/{v}/activar` vuelve a calcular desde su carpeta y la pone en uso.

**Al arrancar** se activa la última versión publicada. Si no hay ninguna, se usan los archivos del reto (`RIESGO_DATOS=/app/datos`, ya configurado en el Dockerfile).

## Reglas

- Solo el rol **Planeación** puede cargar y publicar (política de autorización; skill `auth-and-authorization`).
- `hogares.csv` tiene datos personales (Ley 1581): se queda en el servidor y nunca se expone en la API pública.
- Formatos: CSV con coma, UTF-8 y las mismas columnas del reto; GeoJSON en WGS84. El Excel no se procesa: hay que exportarlo a CSV.
- Antes de reemplazar el estado, valida que cada vivienda caiga en el territorio o que se pueda corregir (la regla de coordenadas invertidas ya lo hace).

## Por qué Calidad de datos sigue en la app

Es el resultado de cada carga, no una pantalla decorativa:
- dice qué se arregló;
- dice qué se rellenó (y por eso hay que visitar);
- dice qué viviendas tienen datos contradictorios.

Para el jurado responde el criterio de calidad técnica (25 %): «detectó y trató los errores del sample».
