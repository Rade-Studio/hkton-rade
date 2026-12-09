//! Limpieza del sample: cada regla deja constancia de qué encontró y qué hizo.

use crate::datos::{Datos, Inmueble, punto_en_poligono};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Año de corte: el diccionario define 2026 como "construcción nueva detectada este año".
pub const ANIO_CONSTRUCCION_NUEVA: u32 = 2026;
/// Corte de los datos del reto: fecha en que se entregó el sample (inicio de la hackatón).
/// El README no declara una fecha de corte; un evento posterior no pudo haber ocurrido aún.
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
        normalizar_barrios(&mut datos.inmuebles),
    ];
    reglas.extend(imputar_vulnerabilidad_fisica(&mut datos.inmuebles));
    reglas.extend(marcar_construcciones_nuevas(&mut datos.inmuebles));
    reglas.push(verificar_amenaza_geometrica(&mut datos));
    reglas.push(marcar_multiamenaza(&mut datos));
    reglas.push(marcar_eventos_posteriores_al_corte(&mut datos));
    reglas.push(marcar_sin_poblacion(&mut datos.inmuebles));
    reglas.extend(verificar_hogares(&datos));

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

/// Vulnerabilidad de cada categoría (misma escala que el modelo): desempata la moda a favor de la más vulnerable.
fn vulnerabilidad_material(m: &str) -> f64 {
    crate::modelo::valor_material(m)
}

fn vulnerabilidad_estado(e: &str) -> f64 {
    crate::modelo::valor_estado(e)
}

/// Moda determinista: mayor frecuencia y, en empate, la categoría más vulnerable (criterio conservador).
/// Devuelve también si hubo empate.
fn moda<'a>(
    valores: impl Iterator<Item = &'a str>,
    vulnerabilidad: fn(&str) -> f64,
) -> Option<(String, bool)> {
    let mut conteo: BTreeMap<&str, usize> = BTreeMap::new();
    for v in valores {
        *conteo.entry(v).or_default() += 1;
    }
    let maximo = *conteo.values().max()?;
    let empatadas: Vec<&str> = conteo
        .into_iter()
        .filter(|&(_, n)| n == maximo)
        .map(|(v, _)| v)
        .collect();
    let elegida = empatadas
        .iter()
        .copied()
        .max_by(|a, b| vulnerabilidad(a).total_cmp(&vulnerabilidad(b)).then_with(|| b.cmp(a)))?;
    Some((elegida.to_string(), empatadas.len() > 1))
}

type Campo = fn(&mut Inmueble) -> &mut Option<String>;

/// Imputa un campo con la moda de los inmuebles de la misma zona y tipo de ocupación
/// (respaldo: la misma zona). Las modas se calculan con los datos originales, antes de imputar.
/// Devuelve los ids imputados y los que se resolvieron por desempate.
fn imputar(
    inmuebles: &mut [Inmueble],
    campo: Campo,
    vulnerabilidad: fn(&str) -> f64,
) -> (Vec<String>, Vec<String>) {
    let mut por_grupo: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    let mut por_zona: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for i in inmuebles.iter_mut() {
        let (zona, ocupacion) = (i.id_zona.clone(), i.tipo_ocupacion.clone());
        if let Some(v) = campo(i).clone() {
            por_grupo.entry((zona.clone(), ocupacion)).or_default().push(v.clone());
            por_zona.entry(zona).or_default().push(v);
        }
    }
    let (mut ids, mut empates) = (Vec::new(), Vec::new());
    for i in inmuebles.iter_mut() {
        if campo(i).is_some() {
            continue;
        }
        let grupo = por_grupo
            .get(&(i.id_zona.clone(), i.tipo_ocupacion.clone()))
            .or_else(|| por_zona.get(&i.id_zona));
        if let Some((valor, empate)) =
            grupo.and_then(|v| moda(v.iter().map(String::as_str), vulnerabilidad))
        {
            *campo(i) = Some(valor);
            if empate {
                empates.push(i.id_inmueble.clone());
            }
        }
        i.marcar("dato_imputado");
        i.marcar("requiere_visita");
        ids.push(i.id_inmueble.clone());
    }
    (ids, empates)
}

/// Imputa material y estado estructural; la tercera regla registra los empates resueltos.
fn imputar_vulnerabilidad_fisica(inmuebles: &mut [Inmueble]) -> [ReglaCalidad; 3] {
    let (material, mut empates) = imputar(
        inmuebles,
        |i| &mut i.material_predominante,
        vulnerabilidad_material,
    );
    let (estado, empates_estado) = imputar(
        inmuebles,
        |i| &mut i.estado_estructural,
        vulnerabilidad_estado,
    );
    empates.extend(empates_estado);
    [
        regla(
            "material_vacio",
            "material_predominante sin dato.",
            "Se imputa la moda de inmuebles de la misma zona y tipo de ocupación, y se marca para visita técnica.",
            material,
        ),
        regla(
            "estado_estructural_vacio",
            "estado_estructural sin dato.",
            "Se imputa la moda de inmuebles de la misma zona y tipo de ocupación, y se marca para visita técnica.",
            estado,
        ),
        regla(
            "imputacion_con_empate",
            "Imputaciones donde dos categorías empataron en frecuencia.",
            "Se elige la categoría más vulnerable (criterio conservador) y queda registrada.",
            empates,
        ),
    ]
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

fn marcar_eventos_posteriores_al_corte(datos: &mut Datos) -> ReglaCalidad {
    let mut ids = Vec::new();
    for e in &mut datos.eventos {
        if e.fecha.as_str() > FECHA_CORTE {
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
