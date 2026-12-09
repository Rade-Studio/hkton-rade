//! «Condición de hoy» por zona: reglas simples, cada una con su dato, su umbral y su fuente.
//! No cambia el puntaje de riesgo ni el plan: es una capa aparte para avisar.

use crate::fuentes::{Encendidas, IdFuente};
use crate::lectura::{Punto, SerieNasa, SerieOpenMeteo};
use serde::Serialize;

/// Umbrales de las reglas. Todos visibles y ajustables.
#[derive(Debug, Clone, Serialize)]
pub struct Parametros {
    /// Lluvia en 24 h desde la que se espera un deslizamiento. Por defecto, la menor lluvia
    /// con la que ocurrió un deslizamiento en `eventos_historicos.csv` (redondeada hacia abajo).
    pub ladera_lluvia_24h_alerta: f64,
    pub ladera_lluvia_24h_atencion: f64,
    pub ladera_lluvia_72h_pasada_atencion: f64,
    /// Humedad del suelo entre 9 y 27 cm (m³/m³) desde la que se considera saturado.
    /// Solo cuenta junto con lluvia: en suelos arcillosos un suelo húmedo sin lluvia es normal.
    pub ladera_suelo_saturado: f64,
    /// Con el suelo saturado, esta lluvia (pasada o esperada) ya pide atención.
    pub ladera_lluvia_con_suelo_saturado_atencion: f64,
    /// Con el suelo saturado, basta esta lluvia de los últimos 3 días para alertar.
    pub ladera_lluvia_72h_con_suelo_saturado: f64,
    /// Humedad superficial satelital de NASA (0 a 1) que se considera suelo húmedo.
    pub ladera_nasa_suelo_humedo: f64,
    pub incendio_tmax: f64,
    pub incendio_hr_min: f64,
    /// km/h.
    pub incendio_viento: f64,
    pub incendio_dias_secos: u32,
    /// Un día cuenta como seco con menos de esta lluvia (mm).
    pub incendio_lluvia_dia_seco: f64,
    /// Proporción de la lluvia normal del mes por debajo de la cual el mes está «más seco de lo normal».
    pub incendio_deficit: f64,
}

impl Default for Parametros {
    fn default() -> Self {
        Self {
            ladera_lluvia_24h_alerta: 45.0,
            ladera_lluvia_24h_atencion: 25.0,
            ladera_lluvia_72h_pasada_atencion: 40.0,
            ladera_suelo_saturado: 0.40,
            ladera_lluvia_con_suelo_saturado_atencion: 10.0,
            ladera_lluvia_72h_con_suelo_saturado: 20.0,
            ladera_nasa_suelo_humedo: 0.70,
            incendio_tmax: 33.0,
            incendio_hr_min: 45.0,
            incendio_viento: 20.0,
            incendio_dias_secos: 10,
            incendio_lluvia_dia_seco: 1.0,
            incendio_deficit: 0.5,
        }
    }
}

impl Parametros {
    /// Ajusta el umbral de alerta de ladera a la menor lluvia de un deslizamiento registrado.
    pub fn con_eventos(mut self, datos: &riesgo::Datos) -> Self {
        let minimo = datos
            .eventos
            .iter()
            .filter(|e| e.tipo_evento == "Deslizamiento")
            .map(|e| e.lluvia_mm_24h)
            .fold(f64::INFINITY, f64::min);
        if minimo.is_finite() {
            self.ladera_lluvia_24h_alerta = minimo.floor();
        }
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Nivel {
    SinDatos,
    Normal,
    Atencion,
    Alerta,
}

#[derive(Debug, Clone, Serialize)]
pub struct Motivo {
    pub texto: String,
    pub fuente: IdFuente,
    /// Si esta condición se cumple (sube el nivel).
    pub cumple: bool,
    /// Fecha del dato cuando no es de hoy (NASA llega con retraso).
    pub fecha_dato: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Dia {
    pub fecha: String,
    pub nivel: Nivel,
    pub texto: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CondicionZona {
    pub id_zona: String,
    pub nombre_zona: String,
    pub amenaza: &'static str,
    pub nivel: Nivel,
    /// Nombre del nivel para mostrar (en incendio: Bajo, Moderado, Alto, Muy alto).
    pub etiqueta: String,
    /// Una frase que entiende cualquier funcionario.
    pub resumen: String,
    pub motivos: Vec<Motivo>,
    /// Próximos días (estimación a futuro). Vacío si no hay pronóstico.
    pub dias: Vec<Dia>,
    /// Aviso cuando falta una fuente (apagada o sin respuesta).
    pub aviso: Option<String>,
    pub fuentes_usadas: Vec<IdFuente>,
}

fn suma(v: &[Option<f64>]) -> f64 {
    v.iter().flatten().sum()
}

fn maximo(v: &[Option<f64>]) -> Option<f64> {
    v.iter().flatten().copied().reduce(f64::max)
}

fn falta(nombre: &str, encendida: bool) -> String {
    if encendida {
        format!("{nombre} no respondió")
    } else {
        format!("{nombre} está apagada")
    }
}

fn fecha_nasa(f: &str) -> String {
    format!("{}-{}-{}", &f[..4], &f[4..6], &f[6..8])
}

fn etiqueta_general(n: Nivel) -> &'static str {
    match n {
        Nivel::SinDatos => "Sin datos",
        Nivel::Normal => "Normal",
        Nivel::Atencion => "Atención",
        Nivel::Alerta => "Alerta",
    }
}

/// Evalúa todas las zonas. `om` va alineado con `puntos`; `None` si Open-Meteo está apagada o falló.
pub fn evaluar(
    puntos: &[Punto],
    om: Option<&[SerieOpenMeteo]>,
    nasa: Option<(&SerieNasa, &[f64; 12])>,
    encendidas: Encendidas,
    p: &Parametros,
) -> Vec<CondicionZona> {
    puntos
        .iter()
        .enumerate()
        .map(|(k, punto)| {
            let serie = om.and_then(|s| s.get(k));
            match punto.amenaza {
                "ladera" => ladera(punto, serie, nasa.map(|n| n.0), encendidas, p),
                _ => incendio(punto, serie, nasa, encendidas, p),
            }
        })
        .collect()
}

pub fn ladera(
    punto: &Punto,
    om: Option<&SerieOpenMeteo>,
    nasa: Option<&SerieNasa>,
    enc: Encendidas,
    p: &Parametros,
) -> CondicionZona {
    let mut motivos = Vec::new();
    let mut nivel = Nivel::SinDatos;
    let mut dias = Vec::new();
    let mut usadas = Vec::new();
    let mut aviso = None;

    if let Some((s, i)) = om.and_then(|s| s.indice_ahora().map(|i| (s, i))) {
        usadas.push(IdFuente::OpenMeteo);
        let pasada = suma(&s.lluvia_h[i.saturating_sub(71)..=i]);
        let fin = (i + 72).min(s.lluvia_h.len().saturating_sub(1));
        let proxima24 = (i + 1..=fin.saturating_sub(23))
            .map(|a| suma(&s.lluvia_h[a..a + 24]))
            .fold(0.0, f64::max);
        let suelo = s.suelo_h.get(i).copied().flatten();
        let suelo_max = maximo(&s.suelo_h[i..=fin]);

        let alerta_lluvia = proxima24 >= p.ladera_lluvia_24h_alerta;
        let suelo_sat = suelo_max.is_some_and(|v| v >= p.ladera_suelo_saturado);
        let alerta_suelo = suelo_sat && pasada >= p.ladera_lluvia_72h_con_suelo_saturado;
        let lluvia_con_suelo = pasada.max(proxima24) >= p.ladera_lluvia_con_suelo_saturado_atencion;
        let atencion = proxima24 >= p.ladera_lluvia_24h_atencion
            || pasada >= p.ladera_lluvia_72h_pasada_atencion
            || (suelo_sat && lluvia_con_suelo);
        nivel = if alerta_lluvia || alerta_suelo {
            Nivel::Alerta
        } else if atencion {
            Nivel::Atencion
        } else {
            Nivel::Normal
        };

        motivos.push(Motivo {
            texto: format!(
                "Se esperan hasta {proxima24:.0} mm de lluvia en 24 h en los próximos 3 días (alerta desde {:.0} mm, la menor lluvia con la que hubo deslizamientos aquí)",
                p.ladera_lluvia_24h_alerta
            ),
            fuente: IdFuente::OpenMeteo,
            cumple: proxima24 >= p.ladera_lluvia_24h_atencion,
            fecha_dato: None,
        });
        motivos.push(Motivo {
            texto: format!(
                "Llovieron {pasada:.0} mm en los últimos 3 días (atención desde {:.0} mm)",
                p.ladera_lluvia_72h_pasada_atencion
            ),
            fuente: IdFuente::OpenMeteo,
            cumple: pasada >= p.ladera_lluvia_72h_pasada_atencion || alerta_suelo,
            fecha_dato: None,
        });
        if let Some(v) = suelo.or(suelo_max) {
            motivos.push(Motivo {
                texto: format!(
                    "Humedad del suelo: {:.0} % de agua, hasta {:.0} % en 3 días (saturado desde {:.0} %; solo cuenta si además llueve {:.0} mm o más)",
                    v * 100.0,
                    suelo_max.unwrap_or(v) * 100.0,
                    p.ladera_suelo_saturado * 100.0,
                    p.ladera_lluvia_con_suelo_saturado_atencion
                ),
                fuente: IdFuente::OpenMeteo,
                cumple: suelo_sat && lluvia_con_suelo,
                fecha_dato: None,
            });
        }

        if let Some(h) = s.indice_hoy() {
            for d in h..s.dias.len() {
                let lluvia = s.lluvia_d.get(d).copied().flatten().unwrap_or(0.0);
                let horas: Vec<usize> = (0..s.horas.len())
                    .filter(|&k| s.horas[k].starts_with(&s.dias[d]))
                    .collect();
                let suelo_dia = horas
                    .iter()
                    .filter_map(|&k| s.suelo_h.get(k).copied().flatten())
                    .reduce(f64::max);
                let n = if lluvia >= p.ladera_lluvia_24h_alerta {
                    Nivel::Alerta
                } else if lluvia >= p.ladera_lluvia_24h_atencion
                    || (suelo_dia.is_some_and(|v| v >= p.ladera_suelo_saturado)
                        && lluvia >= p.ladera_lluvia_con_suelo_saturado_atencion)
                {
                    Nivel::Atencion
                } else {
                    Nivel::Normal
                };
                let suelo_txt = suelo_dia
                    .map(|v| format!(", suelo {:.0} %", v * 100.0))
                    .unwrap_or_default();
                dias.push(Dia {
                    fecha: s.dias[d].clone(),
                    nivel: n,
                    texto: format!("{lluvia:.0} mm de lluvia{suelo_txt}"),
                });
            }
        }
    } else {
        aviso = Some(format!(
            "Sin pronóstico: {}.",
            falta("Open-Meteo", enc.open_meteo)
        ));
    }

    if let Some(n) = nasa
        && let Some(u) = n.ultimo_valido()
    {
        usadas.push(IdFuente::NasaPower);
        let lluvia3 = suma(&n.lluvia[u.saturating_sub(2)..=u]);
        let suelo = n.suelo[u];
        let humedo = suelo.is_some_and(|v| v >= p.ladera_nasa_suelo_humedo);
        if let Some(v) = suelo {
            motivos.push(Motivo {
                texto: format!(
                    "El satélite marca la capa superficial del suelo al {:.0} % de saturación (húmedo desde {:.0} %)",
                    v * 100.0,
                    p.ladera_nasa_suelo_humedo * 100.0
                ),
                fuente: IdFuente::NasaPower,
                cumple: humedo,
                fecha_dato: Some(fecha_nasa(&n.fechas[u])),
            });
        }
        if nivel == Nivel::SinDatos {
            motivos.push(Motivo {
                texto: format!("El satélite midió {lluvia3:.0} mm en los últimos 3 días con dato"),
                fuente: IdFuente::NasaPower,
                cumple: lluvia3 >= p.ladera_lluvia_72h_pasada_atencion,
                fecha_dato: Some(fecha_nasa(&n.fechas[u])),
            });
            nivel = if humedo || lluvia3 >= p.ladera_lluvia_72h_pasada_atencion {
                Nivel::Atencion
            } else {
                Nivel::Normal
            };
            aviso = Some(format!(
                "Solo con datos del satélite del {} (llegan con retraso). Sin pronóstico: {}.",
                fecha_nasa(&n.fechas[u]),
                falta("Open-Meteo", enc.open_meteo)
            ));
        } else if humedo && nivel == Nivel::Normal {
            nivel = Nivel::Atencion;
        }
    } else if !enc.nasa_power && nivel != Nivel::SinDatos {
        aviso = Some("Sin confirmación por satélite: NASA POWER está apagada.".into());
    }

    if nivel == Nivel::SinDatos {
        aviso = Some(format!(
            "No se puede calcular: {} y {}.",
            falta("Open-Meteo", enc.open_meteo),
            falta("NASA POWER", enc.nasa_power)
        ));
    }
    let resumen = match nivel {
        Nivel::Alerta => "Ladera con riesgo alto de deslizarse: lluvia fuerte o suelo saturado.",
        Nivel::Atencion => "Ladera húmeda o con lluvia esperada: vigilar grietas y drenajes.",
        Nivel::Normal => "Ladera sin lluvia importante ni suelo saturado.",
        Nivel::SinDatos => "No hay datos del clima para esta zona.",
    };
    CondicionZona {
        id_zona: punto.id_zona.clone(),
        nombre_zona: punto.nombre_zona.clone(),
        amenaza: "ladera",
        nivel,
        etiqueta: etiqueta_general(nivel).into(),
        resumen: resumen.into(),
        motivos,
        dias,
        aviso,
        fuentes_usadas: usadas,
    }
}

/// Días seguidos sin lluvia que terminan en `hasta`.
fn dias_secos(lluvia: &[Option<f64>], hasta: usize, limite: f64) -> u32 {
    lluvia[..=hasta]
        .iter()
        .rev()
        .take_while(|v| v.is_some_and(|x| x < limite))
        .count() as u32
}

fn nivel_fuego(puntos: u32) -> (Nivel, &'static str) {
    match puntos {
        0 | 1 => (Nivel::Normal, "Bajo"),
        2 => (Nivel::Atencion, "Moderado"),
        3 => (Nivel::Alerta, "Alto"),
        _ => (Nivel::Alerta, "Muy alto"),
    }
}

/// Mes (0 = enero) de una fecha `AAAA-MM-DD` o `AAAAMMDD`.
fn mes(fecha: &str) -> usize {
    let f: String = fecha.chars().filter(char::is_ascii_digit).collect();
    f[4..6].parse::<usize>().unwrap_or(1).saturating_sub(1)
}

pub fn incendio(
    punto: &Punto,
    om: Option<&SerieOpenMeteo>,
    nasa: Option<(&SerieNasa, &[f64; 12])>,
    enc: Encendidas,
    p: &Parametros,
) -> CondicionZona {
    let mut motivos = Vec::new();
    let mut usadas = Vec::new();
    let mut dias = Vec::new();
    let mut aviso = None;

    // Mes más seco de lo normal: lluvia de los últimos 30 días satelitales contra el promedio desde 1981.
    let deficit = nasa.and_then(|(n, clima)| {
        let u = n.ultimo_valido()?;
        let desde = u.saturating_sub(29);
        let llovio = suma(&n.lluvia[desde..=u]);
        let normal = clima[mes(&n.fechas[u])] * (u - desde + 1) as f64;
        Some((llovio, normal, fecha_nasa(&n.fechas[u])))
    });
    let seco_mes = deficit
        .as_ref()
        .is_some_and(|(l, n, _)| *n > 0.0 && *l < p.incendio_deficit * n);
    if let Some((llovio, normal, fecha)) = &deficit {
        usadas.push(IdFuente::NasaPower);
        motivos.push(Motivo {
            texto: format!(
                "Llovieron {llovio:.0} mm en 30 días; lo normal en esta época es {normal:.0} mm (cuenta si es menos de la mitad)"
            ),
            fuente: IdFuente::NasaPower,
            cumple: seco_mes,
            fecha_dato: Some(fecha.clone()),
        });
    }

    let condiciones = |tmax: Option<f64>,
                       hr: Option<f64>,
                       viento: Option<f64>,
                       secos: u32|
     -> [(bool, String); 4] {
        [
            (
                tmax.is_some_and(|v| v >= p.incendio_tmax),
                format!(
                    "Temperatura máxima {:.0} °C (cuenta desde {:.0} °C)",
                    tmax.unwrap_or(f64::NAN),
                    p.incendio_tmax
                ),
            ),
            (
                hr.is_some_and(|v| v <= p.incendio_hr_min),
                format!(
                    "Humedad del aire {:.0} % (cuenta si baja de {:.0} %)",
                    hr.unwrap_or(f64::NAN),
                    p.incendio_hr_min
                ),
            ),
            (
                viento.is_some_and(|v| v >= p.incendio_viento),
                format!(
                    "Viento de hasta {:.0} km/h (cuenta desde {:.0} km/h)",
                    viento.unwrap_or(f64::NAN),
                    p.incendio_viento
                ),
            ),
            (
                secos >= p.incendio_dias_secos,
                format!(
                    "{secos} días seguidos sin lluvia (cuenta desde {})",
                    p.incendio_dias_secos
                ),
            ),
        ]
    };

    let mut puntos_hoy = None;
    if let Some((s, h)) = om.and_then(|s| s.indice_hoy().map(|h| (s, h))) {
        usadas.insert(0, IdFuente::OpenMeteo);
        for d in h..s.dias.len() {
            let c = condiciones(
                s.tmax_d.get(d).copied().flatten(),
                s.hrmin_d.get(d).copied().flatten(),
                s.viento_max_d.get(d).copied().flatten(),
                dias_secos(&s.lluvia_d, d, p.incendio_lluvia_dia_seco),
            );
            let pts = c.iter().filter(|x| x.0).count() as u32 + u32::from(seco_mes);
            let (n, etq) = nivel_fuego(pts);
            if d == h {
                puntos_hoy = Some(pts);
                for (cumple, texto) in c {
                    motivos.push(Motivo {
                        texto,
                        fuente: IdFuente::OpenMeteo,
                        cumple,
                        fecha_dato: None,
                    });
                }
            }
            dias.push(Dia {
                fecha: s.dias[d].clone(),
                nivel: n,
                texto: format!("{etq}: {pts} de 5 condiciones"),
            });
        }
    } else if let Some((n, _)) = nasa
        && let Some(u) = n.ultimo_valido()
    {
        let c = condiciones(
            n.tmax[u],
            n.hr[u],
            n.viento[u].map(|v| v * 3.6),
            dias_secos(&n.lluvia, u, p.incendio_lluvia_dia_seco),
        );
        let pts = c.iter().filter(|x| x.0).count() as u32 + u32::from(seco_mes);
        puntos_hoy = Some(pts);
        for (cumple, texto) in c {
            motivos.push(Motivo {
                texto,
                fuente: IdFuente::NasaPower,
                cumple,
                fecha_dato: Some(fecha_nasa(&n.fechas[u])),
            });
        }
        aviso = Some(format!(
            "Solo con datos del satélite del {} (humedad y viento son promedios del día). Sin pronóstico: {}.",
            fecha_nasa(&n.fechas[u]),
            falta("Open-Meteo", enc.open_meteo)
        ));
    }

    let (nivel, etiqueta) = match puntos_hoy {
        Some(pts) => {
            let (n, e) = nivel_fuego(pts);
            (n, e.to_string())
        }
        None => {
            aviso = Some(format!(
                "No se puede calcular: {} y {}.",
                falta("Open-Meteo", enc.open_meteo),
                falta("NASA POWER", enc.nasa_power)
            ));
            (Nivel::SinDatos, "Sin datos".to_string())
        }
    };
    if aviso.is_none() && !enc.nasa_power {
        aviso = Some("Sin comparar con la lluvia normal del mes: NASA POWER está apagada.".into());
    }
    let resumen = match (nivel, puntos_hoy) {
        (Nivel::SinDatos, _) => "No hay datos del clima para esta zona.".to_string(),
        (_, Some(pts)) => {
            format!("Se cumplen {pts} de 5 condiciones que facilitan un incendio de vegetación.")
        }
        _ => String::new(),
    };
    CondicionZona {
        id_zona: punto.id_zona.clone(),
        nombre_zona: punto.nombre_zona.clone(),
        amenaza: "incendio",
        nivel,
        etiqueta,
        resumen,
        motivos,
        dias,
        aviso,
        fuentes_usadas: usadas,
    }
}
