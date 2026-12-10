//! Limpieza del sample: cada regla deja constancia de qué encontró y qué hizo.

use crate::datos::{Datos, Inmueble, punto_en_poligono};
use crate::modelo::{valor_estado, valor_material};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Año de corte: el diccionario define 2026 como "construcción nueva detectada este año".
pub const ANIO_CONSTRUCCION_NUEVA: u32 = 2026;
/// Corte de los datos del reto: 2026-12-09, el día en que se entregó el sample según la agenda
/// del reto. Es una suposición del equipo: el README del sample solo dice «2015–2026».
/// Se compara como fecha `AAAA-MM-DD`, nunca como texto.
pub const FECHA_CORTE: &str = "2026-12-09";
/// Margen en grados alrededor del GeoJSON para aceptar una coordenada como del territorio.
const MARGEN_TERRITORIO_GRADOS: f64 = 0.1;

#[derive(Debug, Clone, Serialize)]
pub struct ReglaCalidad {
    pub regla: String,
    pub descripcion: String,
    pub accion: String,
    pub conteo: usize,
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct Totales {
    pub inmuebles: usize,
    pub hogares: usize,
    pub personas: u32,
    pub menores_5: u32,
    pub adultos_mayores: u32,
    pub personas_discapacidad: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Calidad {
    pub filas_leidas: usize,
    pub reglas: Vec<ReglaCalidad>,
    pub totales: Totales,
}

impl Calidad {
    pub fn regla(&self, nombre: &str) -> Option<&ReglaCalidad> {
        self.reglas.iter().find(|r| r.regla == nombre)
    }
}

/// Fecha estricta `AAAA-MM-DD` como (año, mes, día); `None` si no es una fecha del calendario.
pub fn leer_fecha(texto: &str) -> Option<(u32, u32, u32)> {
    let b = texto.as_bytes();
    let digitos = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || !digitos(0..4)
        || !digitos(5..7)
        || !digitos(8..10)
    {
        return None;
    }
    let anio: u32 = texto[0..4].parse().ok()?;
    let mes: u32 = texto[5..7].parse().ok()?;
    let dia: u32 = texto[8..10].parse().ok()?;
    let bisiesto =
        anio.is_multiple_of(4) && (!anio.is_multiple_of(100) || anio.is_multiple_of(400));
    let dias_mes = match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if bisiesto => 29,
        2 => 28,
        _ => return None,
    };
    (1..=dias_mes).contains(&dia).then_some((anio, mes, dia))
}

/// Fecha opcional legible; vacía o ilegible da `None` (la ilegible la reporta `fecha_invalida`).
fn fecha_legible(fecha: &Option<String>) -> Option<(u32, u32, u32)> {
    fecha.as_deref().and_then(leer_fecha)
}

/// Regla que publica solo el total, sin ids (por privacidad).
fn regla_solo_conteo(regla: &str, descripcion: &str, accion: &str, conteo: usize) -> ReglaCalidad {
    ReglaCalidad {
        regla: regla.into(),
        descripcion: descripcion.into(),
        accion: accion.into(),
        conteo,
        ids: Vec::new(),
    }
}

fn regla(regla: &str, descripcion: &str, accion: &str, ids: Vec<String>) -> ReglaCalidad {
    ReglaCalidad {
        regla: regla.into(),
        descripcion: descripcion.into(),
        accion: accion.into(),
        conteo: ids.len(),
        ids,
    }
}

/// Aplica todas las reglas de limpieza y devuelve los datos limpios y el reporte.
pub fn limpiar(mut datos: Datos) -> (Datos, Calidad) {
    let filas_leidas = datos.inmuebles.len();
    let mut reglas = vec![
        quitar_duplicados(&mut datos.inmuebles),
        corregir_coordenadas(&mut datos),
        marcar_fuera_del_territorio(&mut datos),
        verificar_geometrias(&datos),
        marcar_zona_inexistente(&mut datos),
        normalizar_barrios(&mut datos.inmuebles),
    ];
    let mut imputacion = Imputacion::default();
    reglas.push(imputar_material(&mut datos.inmuebles, &mut imputacion));
    reglas.push(imputar_estado(&mut datos.inmuebles, &mut imputacion));
    reglas.extend(imputacion.reglas());
    reglas.extend(marcar_construcciones_nuevas(&mut datos.inmuebles));
    reglas.push(verificar_amenaza_geometrica(&mut datos));
    reglas.push(marcar_multiamenaza(&mut datos));
    reglas.push(marcar_poligono_de_otra_zona(&mut datos));
    reglas.push(marcar_fechas_invalidas(&datos));
    reglas.push(marcar_eventos_posteriores_al_corte(&mut datos));
    reglas.push(marcar_sin_poblacion(&mut datos.inmuebles));
    reglas.extend(verificar_hogares(&datos));
    reglas.extend(marcar_fechas_antes_de_construccion(&mut datos.inmuebles));
    reglas.push(marcar_jefe_mayor_sin_adultos_mayores(&datos));
    reglas.push(marcar_direccion_repetida(&mut datos.inmuebles));

    let totales = Totales {
        inmuebles: datos.inmuebles.len(),
        hogares: datos.hogares.len(),
        personas: datos.inmuebles.iter().map(|i| i.num_personas).sum(),
        menores_5: datos.inmuebles.iter().map(|i| i.menores_5).sum(),
        adultos_mayores: datos.inmuebles.iter().map(|i| i.adultos_mayores).sum(),
        personas_discapacidad: datos
            .inmuebles
            .iter()
            .map(|i| i.personas_discapacidad)
            .sum(),
    };
    (
        datos,
        Calidad {
            filas_leidas,
            reglas,
            totales,
        },
    )
}

fn quitar_duplicados(inmuebles: &mut Vec<Inmueble>) -> ReglaCalidad {
    let mut vistas = HashSet::new();
    let mut ids = Vec::new();
    inmuebles.retain(|i| {
        let nueva = vistas.insert(i.fila_cruda.clone());
        if !nueva {
            ids.push(i.id_inmueble.clone());
        }
        nueva
    });
    // Mismo id con contenido distinto: no se puede resolver solo, se deja la primera y se reporta.
    let mut por_id = HashSet::new();
    let mut conflictos = Vec::new();
    inmuebles.retain(|i| {
        let nueva = por_id.insert(i.id_inmueble.clone());
        if !nueva {
            conflictos.push(i.id_inmueble.clone());
        }
        nueva
    });
    ids.extend(conflictos);
    regla(
        "filas_duplicadas",
        "Filas repetidas en inmuebles.csv (misma fila completa o mismo id_inmueble).",
        "Se conserva la primera aparición y se descartan las demás.",
        ids,
    )
}

fn caja_territorio(datos: &Datos) -> (f64, f64, f64, f64) {
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for zona in datos.zonas.values() {
        for anillo in [&zona.poligono_alta, &zona.poligono_media]
            .into_iter()
            .flatten()
        {
            for &(x, y) in anillo {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    let m = MARGEN_TERRITORIO_GRADOS;
    (min_x - m, min_y - m, max_x + m, max_y + m)
}

fn corregir_coordenadas(datos: &mut Datos) -> ReglaCalidad {
    let (min_lon, min_lat, max_lon, max_lat) = caja_territorio(datos);
    let dentro = |lat: f64, lon: f64| {
        (min_lat..=max_lat).contains(&lat) && (min_lon..=max_lon).contains(&lon)
    };
    let mut ids = Vec::new();
    for i in &mut datos.inmuebles {
        if !dentro(i.latitud, i.longitud) && dentro(i.longitud, i.latitud) {
            std::mem::swap(&mut i.latitud, &mut i.longitud);
            i.marcar("coordenadas_invertidas_corregidas");
            ids.push(i.id_inmueble.clone());
        }
    }
    regla(
        "coordenadas_invertidas",
        "Latitud y longitud intercambiadas: el punto cae fuera del territorio y al invertirlo cae dentro.",
        "Se intercambian latitud y longitud.",
        ids,
    )
}

/// Puntos que, ya corregidas las invertidas, siguen fuera de la caja del territorio.
fn marcar_fuera_del_territorio(datos: &mut Datos) -> ReglaCalidad {
    let (min_lon, min_lat, max_lon, max_lat) = caja_territorio(datos);
    let mut ids = Vec::new();
    for i in &mut datos.inmuebles {
        if !((min_lat..=max_lat).contains(&i.latitud) && (min_lon..=max_lon).contains(&i.longitud))
        {
            i.marcar("fuera_del_territorio");
            ids.push(i.id_inmueble.clone());
        }
    }
    regla(
        "fuera_del_territorio",
        "Coordenadas que, después de corregir las invertidas, siguen fuera del territorio del GeoJSON.",
        "Se conserva el inmueble y se marca para verificar su ubicación.",
        ids,
    )
}

/// Un anillo sirve si tiene al menos 4 posiciones, cierra y todas son (lon, lat) finitas en rango.
fn anillo_valido(anillo: &serde_json::Value) -> bool {
    let Some(posiciones) = anillo.as_array() else {
        return false;
    };
    let punto = |p: &serde_json::Value| -> Option<(f64, f64)> {
        let (x, y) = (p.get(0)?.as_f64()?, p.get(1)?.as_f64()?);
        (x.is_finite()
            && y.is_finite()
            && (-180.0..=180.0).contains(&x)
            && (-90.0..=90.0).contains(&y))
        .then_some((x, y))
    };
    let puntos: Option<Vec<(f64, f64)>> = posiciones.iter().map(punto).collect();
    puntos.is_some_and(|p| p.len() >= 4 && p.first() == p.last())
}

/// Zonas cuya geometría no sirve: falta el polígono alto o el medio, o alguno de sus anillos es
/// inválido (ver [`anillo_valido`]). Se lee el GeoJSON original. No revisa autointersecciones.
fn verificar_geometrias(datos: &Datos) -> ReglaCalidad {
    let mut niveles: BTreeMap<&str, Vec<(&str, bool)>> = BTreeMap::new();
    for f in datos.geojson["features"].as_array().into_iter().flatten() {
        let p = &f["properties"];
        let (Some(id), Some("zona")) = (p["id_zona"].as_str(), p["elemento"].as_str()) else {
            continue;
        };
        let g = &f["geometry"];
        let valida = g["type"].as_str() == Some("Polygon")
            && g["coordinates"]
                .as_array()
                .is_some_and(|anillos| !anillos.is_empty() && anillos.iter().all(anillo_valido));
        niveles
            .entry(id)
            .or_default()
            .push((p["nivel_amenaza"].as_str().unwrap_or_default(), valida));
    }
    let ids = datos
        .zonas
        .keys()
        .filter(|id| {
            let poligonos = niveles
                .get(id.as_str())
                .map(Vec::as_slice)
                .unwrap_or_default();
            let tiene = |nivel: &str| poligonos.iter().any(|(n, _)| *n == nivel);
            !tiene("alta") || !tiene("media") || poligonos.iter().any(|(_, valida)| !valida)
        })
        .cloned()
        .collect();
    regla(
        "geometria_invalida",
        "Zonas del GeoJSON sin polígono de amenaza alta o media, con un anillo de menos de 4 posiciones o que no cierra, o con coordenadas no finitas o fuera de rango.",
        "Se reportan las zonas; no se corrige la geometría ni se revisa si un polígono se cruza consigo mismo.",
        ids,
    )
}

/// Inmuebles cuyo `id_zona` no está en el GeoJSON. Se conservan con su zona declarada.
fn marcar_zona_inexistente(datos: &mut Datos) -> ReglaCalidad {
    let mut ids = Vec::new();
    for i in &mut datos.inmuebles {
        if !datos.zonas.contains_key(&i.id_zona) {
            i.marcar("zona_inexistente");
            ids.push(i.id_inmueble.clone());
        }
    }
    regla(
        "zona_inexistente",
        "Inmuebles cuyo id_zona no existe en el GeoJSON de zonas.",
        "Se conservan y se marcan; quedan sin verificación geométrica de su amenaza.",
        ids,
    )
}

fn normalizar_barrios(inmuebles: &mut [Inmueble]) -> ReglaCalidad {
    let mut grafias: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for i in inmuebles.iter() {
        *grafias
            .entry(i.barrio.to_lowercase())
            .or_default()
            .entry(i.barrio.clone())
            .or_default() += 1;
    }
    let canonica: HashMap<String, String> = grafias
        .into_iter()
        .map(|(clave, variantes)| {
            let mejor = variantes
                .into_iter()
                .max_by(|a, b| {
                    a.1.cmp(&b.1)
                        .then_with(|| es_mayusculas(&b.0).cmp(&es_mayusculas(&a.0)))
                })
                .map(|(g, _)| g)
                .unwrap_or_default();
            (clave, mejor)
        })
        .collect();
    let mut ids = Vec::new();
    for i in inmuebles.iter_mut() {
        let correcta = &canonica[&i.barrio.to_lowercase()];
        if &i.barrio != correcta {
            i.barrio = correcta.clone();
            i.marcar("barrio_normalizado");
            ids.push(i.id_inmueble.clone());
        }
    }
    regla(
        "barrios_inconsistentes",
        "Nombres de barrio escritos con otra grafía (por ejemplo en MAYÚSCULAS).",
        "Se reemplazan por la grafía más frecuente del mismo barrio.",
        ids,
    )
}

fn es_mayusculas(s: &str) -> bool {
    s.chars().any(char::is_alphabetic) && s.chars().all(|c| !c.is_lowercase())
}

/// Moda determinista con desempate conservador: mayor frecuencia; en empate, la categoría más
/// vulnerable según la escala del modelo y, si aún empatan, la alfabéticamente menor.
/// El `bool` indica si hubo empate en frecuencia.
fn moda<'a>(
    valores: impl Iterator<Item = &'a str>,
    escala: fn(&str) -> f64,
) -> Option<(String, bool)> {
    let mut conteo: BTreeMap<&str, usize> = BTreeMap::new();
    for v in valores {
        *conteo.entry(v).or_default() += 1;
    }
    let maximo = conteo.values().copied().max()?;
    let empatadas: Vec<&str> = conteo
        .iter()
        .filter(|(_, n)| **n == maximo)
        .map(|(v, _)| *v)
        .collect();
    let elegida = empatadas
        .iter()
        .copied()
        .max_by(|a, b| escala(a).total_cmp(&escala(b)).then_with(|| b.cmp(a)))?;
    Some((elegida.to_string(), empatadas.len() > 1))
}

/// Lo que dejan las dos imputaciones: empates resueltos y vacíos sin valor.
#[derive(Default)]
struct Imputacion {
    empates: Vec<String>,
    sin_imputar: Vec<String>,
}

impl Imputacion {
    /// Asigna la moda del grupo; si no hay, deja el vacío y lo reporta.
    fn asignar(&mut self, i: &mut Inmueble, moda: Option<(String, bool)>) -> Option<String> {
        i.marcar("requiere_visita");
        match moda {
            Some((valor, empate)) => {
                i.marcar("dato_imputado");
                if empate && !self.empates.contains(&i.id_inmueble) {
                    self.empates.push(i.id_inmueble.clone());
                }
                Some(valor)
            }
            None => {
                if !self.sin_imputar.contains(&i.id_inmueble) {
                    self.sin_imputar.push(i.id_inmueble.clone());
                }
                None
            }
        }
    }

    fn reglas(self) -> [ReglaCalidad; 2] {
        [
            regla(
                "imputacion_con_empate",
                "Al rellenar material o estado, dos o más categorías empataron en frecuencia en el grupo.",
                "Se elige la más vulnerable según la escala del modelo (desempate conservador).",
                self.empates,
            ),
            regla(
                "vacio_sin_imputar",
                "Material o estado vacío sin otros inmuebles del mismo grupo de donde tomar el valor.",
                "Se deja vacío y se marca para visita técnica.",
                self.sin_imputar,
            ),
        ]
    }
}

fn imputar_material(inmuebles: &mut [Inmueble], imputacion: &mut Imputacion) -> ReglaCalidad {
    let mut grupos: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for i in inmuebles.iter() {
        if let Some(m) = &i.material_predominante {
            grupos
                .entry((i.id_zona.clone(), i.tipo_ocupacion.clone()))
                .or_default()
                .push(m.clone());
        }
    }
    let mut ids = Vec::new();
    for i in inmuebles
        .iter_mut()
        .filter(|i| i.material_predominante.is_none())
    {
        let clave = (i.id_zona.clone(), i.tipo_ocupacion.clone());
        let moda = grupos
            .get(&clave)
            .and_then(|v| moda(v.iter().map(String::as_str), valor_material));
        i.material_predominante = imputacion.asignar(i, moda);
        ids.push(i.id_inmueble.clone());
    }
    regla(
        "material_vacio",
        "material_predominante sin dato.",
        "Se imputa la moda de inmuebles de la misma zona y tipo de ocupación (en empate, la más vulnerable), y se marca para visita técnica.",
        ids,
    )
}

fn imputar_estado(inmuebles: &mut [Inmueble], imputacion: &mut Imputacion) -> ReglaCalidad {
    let mut grupos: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for i in inmuebles.iter() {
        if let (Some(m), Some(e)) = (&i.material_predominante, &i.estado_estructural) {
            grupos
                .entry((m.clone(), i.tipo_ocupacion.clone()))
                .or_default()
                .push(e.clone());
        }
    }
    let mut ids = Vec::new();
    for i in inmuebles
        .iter_mut()
        .filter(|i| i.estado_estructural.is_none())
    {
        let clave = (
            i.material_predominante.clone().unwrap_or_default(),
            i.tipo_ocupacion.clone(),
        );
        let moda = grupos
            .get(&clave)
            .and_then(|v| moda(v.iter().map(String::as_str), valor_estado));
        i.estado_estructural = imputacion.asignar(i, moda);
        ids.push(i.id_inmueble.clone());
    }
    regla(
        "estado_estructural_vacio",
        "estado_estructural sin dato.",
        "Se imputa la moda de inmuebles del mismo material y tipo de ocupación (en empate, la más vulnerable), y se marca para visita técnica.",
        ids,
    )
}

fn marcar_construcciones_nuevas(inmuebles: &mut [Inmueble]) -> [ReglaCalidad; 2] {
    let (mut nuevas, mut sin_visita) = (Vec::new(), Vec::new());
    for i in inmuebles
        .iter_mut()
        .filter(|i| i.anio_construccion_aprox >= ANIO_CONSTRUCCION_NUEVA)
    {
        i.marcar("construccion_nueva");
        nuevas.push(i.id_inmueble.clone());
        if i.fecha_ultima_visita.is_none() {
            i.marcar("construccion_nueva_sin_visita");
            i.marcar("requiere_visita");
            sin_visita.push(i.id_inmueble.clone());
        }
    }
    [
        regla(
            "construccion_nueva",
            "Construcciones de 2026 en zona de amenaza (ocupación reciente).",
            "Se marcan para control de ocupación en el plan.",
            nuevas,
        ),
        regla(
            "construccion_nueva_sin_visita",
            "Construcciones de 2026 que nunca han tenido visita técnica.",
            "Se marcan para visita técnica prioritaria.",
            sin_visita,
        ),
    ]
}

fn verificar_amenaza_geometrica(datos: &mut Datos) -> ReglaCalidad {
    let mut ids = Vec::new();
    for i in &mut datos.inmuebles {
        let Some(zona) = datos.zonas.get(&i.id_zona) else {
            continue;
        };
        let en = |p: &Option<Vec<(f64, f64)>>| {
            p.as_ref()
                .is_some_and(|a| punto_en_poligono(i.longitud, i.latitud, a))
        };
        let geometrico = if en(&zona.poligono_alta) {
            "alta"
        } else if en(&zona.poligono_media) {
            "media"
        } else {
            "baja"
        };
        i.nivel_amenaza_geometrico = Some(geometrico.to_string());
        if geometrico != i.nivel_amenaza {
            i.marcar("amenaza_inconsistente_con_poligono");
            ids.push(i.id_inmueble.clone());
        }
    }
    regla(
        "amenaza_inconsistente_con_poligono",
        "nivel_amenaza declarado distinto del polígono del GeoJSON donde cae el punto (no anunciado por el organizador).",
        "Se conserva el nivel declarado, se registra el geométrico y se marca para verificación en campo.",
        ids,
    )
}

/// Inmuebles que caen dentro del polígono (alta o media) de una zona con otro tipo de amenaza.
/// El modelo evalúa una sola amenaza por inmueble, así que solo se marcan para revisión.
fn marcar_multiamenaza(datos: &mut Datos) -> ReglaCalidad {
    let mut ids = Vec::new();
    for i in &mut datos.inmuebles {
        let otra_amenaza = datos.zonas.values().any(|z| {
            z.id_zona != i.id_zona
                && z.tipo_amenaza != i.tipo_amenaza
                && [&z.poligono_alta, &z.poligono_media].into_iter().any(|p| {
                    p.as_ref()
                        .is_some_and(|a| punto_en_poligono(i.longitud, i.latitud, a))
                })
        });
        if otra_amenaza {
            i.marcar("multiamenaza");
            ids.push(i.id_inmueble.clone());
        }
    }
    regla(
        "multiamenaza",
        "El inmueble cae dentro del polígono de otra zona con un tipo de amenaza distinto (no anunciado por el organizador).",
        "Se conserva su zona y su amenaza; se marca para revisar las dos amenazas en campo.",
        ids,
    )
}

/// Inmuebles dentro del polígono (alta o media) de otra zona con el mismo tipo de amenaza.
/// El caso de otro tipo de amenaza lo cubre `multiamenaza`.
fn marcar_poligono_de_otra_zona(datos: &mut Datos) -> ReglaCalidad {
    let mut ids = Vec::new();
    for i in &mut datos.inmuebles {
        let otra_zona = datos.zonas.values().any(|z| {
            z.id_zona != i.id_zona
                && z.tipo_amenaza == i.tipo_amenaza
                && [&z.poligono_alta, &z.poligono_media].into_iter().any(|p| {
                    p.as_ref()
                        .is_some_and(|a| punto_en_poligono(i.longitud, i.latitud, a))
                })
        });
        if otra_zona {
            i.marcar("en_poligono_de_otra_zona");
            ids.push(i.id_inmueble.clone());
        }
    }
    regla(
        "en_poligono_de_otra_zona",
        "El inmueble cae dentro del polígono de otra zona con el mismo tipo de amenaza.",
        "Se conserva su zona; se marca para verificar a qué zona pertenece.",
        ids,
    )
}

/// Fechas con contenido que no se pueden leer como `AAAA-MM-DD`. Las vacías opcionales son válidas.
fn marcar_fechas_invalidas(datos: &Datos) -> ReglaCalidad {
    let mut ids: Vec<String> = datos
        .eventos
        .iter()
        .filter(|e| leer_fecha(&e.fecha).is_none())
        .map(|e| e.id_evento.clone())
        .collect();
    let ilegible = |f: &Option<String>| {
        f.as_deref()
            .is_some_and(|t| !t.is_empty() && leer_fecha(t).is_none())
    };
    ids.extend(
        datos
            .inmuebles
            .iter()
            .filter(|i| ilegible(&i.fecha_ultimo_evento) || ilegible(&i.fecha_ultima_visita))
            .map(|i| i.id_inmueble.clone()),
    );
    regla(
        "fecha_invalida",
        "Fecha de evento, de último evento o de última visita que no se puede leer como AAAA-MM-DD.",
        "Se conserva el registro; la fecha no se compara con el corte ni con el año de construcción.",
        ids,
    )
}

fn marcar_eventos_posteriores_al_corte(datos: &mut Datos) -> ReglaCalidad {
    let corte = leer_fecha(FECHA_CORTE);
    let mut ids = Vec::new();
    for e in &mut datos.eventos {
        if leer_fecha(&e.fecha).is_some_and(|f| Some(f) > corte) {
            e.posterior_al_corte = true;
            ids.push(e.id_evento.clone());
        }
    }
    regla(
        "evento_posterior_al_corte",
        "Evento histórico con fecha posterior al corte de los datos (no anunciado por el organizador).",
        "Se conserva en el historial de la zona y se marca para verificar la fecha con el organizador.",
        ids,
    )
}

/// Visitas y eventos con año anterior al de construcción (no anunciado por el organizador).
fn marcar_fechas_antes_de_construccion(inmuebles: &mut [Inmueble]) -> [ReglaCalidad; 2] {
    let (mut visitas, mut eventos) = (Vec::new(), Vec::new());
    for i in inmuebles.iter_mut() {
        let antes = |f: &Option<String>| {
            fecha_legible(f).is_some_and(|(a, _, _)| a < i.anio_construccion_aprox)
        };
        let (visita, evento) = (antes(&i.fecha_ultima_visita), antes(&i.fecha_ultimo_evento));
        if visita {
            i.marcar("visita_anterior_a_construccion");
            visitas.push(i.id_inmueble.clone());
        }
        if evento {
            i.marcar("evento_anterior_a_construccion");
            eventos.push(i.id_inmueble.clone());
        }
    }
    [
        regla(
            "visita_anterior_a_construccion",
            "Última visita técnica con año anterior al año de construcción (no anunciado por el organizador).",
            "Se conserva el dato y se marca para verificar la fecha o el año de construcción.",
            visitas,
        ),
        regla(
            "evento_anterior_a_construccion",
            "Último evento con año anterior al año de construcción (no anunciado por el organizador).",
            "Se conserva el dato y se marca para verificar la fecha o el año de construcción.",
            eventos,
        ),
    ]
}

/// Hogares con jefe en el rango `60+` y 0 adultos mayores. Por privacidad (nunca se expone la
/// edad del jefe de hogar) solo se publica el total: sin ids ni marcas.
fn marcar_jefe_mayor_sin_adultos_mayores(datos: &Datos) -> ReglaCalidad {
    let conteo = datos
        .hogares
        .iter()
        .filter(|h| h.jefe_hogar_rango_edad == "60+" && h.adultos_mayores == 0)
        .count();
    regla_solo_conteo(
        "jefe_mayor_sin_adultos_mayores",
        "Hogares cuyo jefe está en el rango de 60 o más años y que registran 0 adultos mayores (no anunciado por el organizador).",
        "Se reporta solo el total, sin identificar hogares; no se corrige porque el rango incluye 60 años exactos.",
        conteo,
    )
}

/// La misma dirección (sin espacios sobrantes) en inmuebles de barrios distintos. Corre después
/// de quitar duplicados y de normalizar barrios.
fn marcar_direccion_repetida(inmuebles: &mut [Inmueble]) -> ReglaCalidad {
    let mut barrios: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    // Una dirección vacía no identifica nada: nunca cuenta como repetida.
    for i in inmuebles
        .iter()
        .filter(|i| !i.direccion_aprox.trim().is_empty())
    {
        barrios
            .entry(i.direccion_aprox.trim())
            .or_default()
            .insert(i.barrio.as_str());
    }
    let repetidas: HashSet<String> = barrios
        .into_iter()
        .filter(|(_, b)| b.len() > 1)
        .map(|(d, _)| d.to_string())
        .collect();
    let mut ids = Vec::new();
    for i in inmuebles
        .iter_mut()
        .filter(|i| repetidas.contains(i.direccion_aprox.trim()))
    {
        i.marcar("direccion_repetida");
        ids.push(i.id_inmueble.clone());
    }
    regla(
        "direccion_repetida",
        "La misma dirección aparece en inmuebles de barrios distintos (no anunciado por el organizador).",
        "Se conservan los inmuebles y se marcan para verificar la dirección en campo.",
        ids,
    )
}

fn marcar_sin_poblacion(inmuebles: &mut [Inmueble]) -> ReglaCalidad {
    let mut ids = Vec::new();
    for i in inmuebles.iter_mut().filter(|i| i.num_personas == 0) {
        i.marcar("sin_poblacion");
        ids.push(i.id_inmueble.clone());
    }
    regla(
        "sin_poblacion",
        "Inmuebles sin hogares ni personas (comerciales).",
        "Se calculan con exposición de bienes, no de personas.",
        ids,
    )
}

fn verificar_hogares(datos: &Datos) -> [ReglaCalidad; 2] {
    let ids_inmuebles: HashSet<&str> = datos
        .inmuebles
        .iter()
        .map(|i| i.id_inmueble.as_str())
        .collect();
    let huerfanos = datos
        .hogares
        .iter()
        .filter(|h| !ids_inmuebles.contains(h.id_inmueble.as_str()))
        .map(|h| h.id_hogar.clone())
        .collect();
    let mut suma: HashMap<&str, [u32; 5]> = HashMap::new();
    for h in &datos.hogares {
        let s = suma.entry(h.id_inmueble.as_str()).or_default();
        s[0] += 1;
        s[1] += h.num_personas;
        s[2] += h.menores_5;
        s[3] += h.adultos_mayores;
        s[4] += h.personas_discapacidad;
    }
    let descuadres = datos
        .inmuebles
        .iter()
        .filter(|i| {
            let s = suma
                .get(i.id_inmueble.as_str())
                .copied()
                .unwrap_or_default();
            s != [
                i.num_hogares,
                i.num_personas,
                i.menores_5,
                i.adultos_mayores,
                i.personas_discapacidad,
            ]
        })
        .map(|i| i.id_inmueble.clone())
        .collect();
    [
        regla(
            "hogares_huerfanos",
            "Hogares cuyo id_inmueble no existe en inmuebles.csv.",
            "Se reportan; no entran al cálculo.",
            huerfanos,
        ),
        regla(
            "descuadre_inmueble_hogares",
            "Conteos del inmueble (hogares, personas, menores, mayores, discapacidad) distintos de la suma de sus hogares.",
            "Se reportan; el cálculo usa los conteos agregados desde hogares.",
            descuadres,
        ),
    ]
}
