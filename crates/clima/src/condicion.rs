//! «Condición de hoy» por zona: reglas simples, cada una con su dato, su umbral y su fuente.
//! No cambia el puntaje de riesgo ni el plan: es una capa aparte para avisar.

use crate::escenario::resumen_open_meteo;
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
    /// En inundación, la zona pasa a atención desde esta fracción de su umbral de lluvia por hora.
    pub inundacion_atencion_fraccion: f64,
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
            inundacion_atencion_fraccion: 0.7,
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

/// Resultado de la regla de ladera: el nivel y qué condición se cumplió.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReglaLadera {
    pub nivel: Nivel,
    pub por_lluvia_esperada: bool,
    pub por_lluvia_pasada: bool,
    pub por_suelo: bool,
}

/// Regla de ladera, la misma para la condición de hoy y para los escenarios.
/// `proxima24`: mayor lluvia esperada en 24 h; `pasada`: lluvia de los últimos 3 días; `suelo`: humedad (m³/m³).
pub fn regla_ladera(
    proxima24: f64,
    pasada: f64,
    suelo: Option<f64>,
    p: &Parametros,
) -> ReglaLadera {
    let saturado = suelo.is_some_and(|v| v >= p.ladera_suelo_saturado);
    let alerta_suelo = saturado && pasada >= p.ladera_lluvia_72h_con_suelo_saturado;
    let por_suelo =
        saturado && pasada.max(proxima24) >= p.ladera_lluvia_con_suelo_saturado_atencion;
    let por_lluvia_esperada = proxima24 >= p.ladera_lluvia_24h_atencion;
    let por_lluvia_pasada = pasada >= p.ladera_lluvia_72h_pasada_atencion;
    let nivel = if proxima24 >= p.ladera_lluvia_24h_alerta || alerta_suelo {
        Nivel::Alerta
    } else if por_lluvia_esperada || por_lluvia_pasada || por_suelo {
        Nivel::Atencion
    } else {
        Nivel::Normal
    };
    ReglaLadera {
        nivel,
        por_lluvia_esperada,
        por_lluvia_pasada: por_lluvia_pasada || alerta_suelo,
        por_suelo,
    }
}

/// Las 4 condiciones de incendio que dependen del tiempo; la quinta es «mes más seco de lo normal».
pub fn condiciones_incendio(
    tmax: Option<f64>,
    hr_min: Option<f64>,
    viento: Option<f64>,
    dias_secos: u32,
    p: &Parametros,
) -> [(bool, String); 4] {
    let n = |v: Option<f64>| {
        v.map(|x| format!("{x:.0}"))
            .unwrap_or_else(|| "sin dato".into())
    };
    [
        (
            tmax.is_some_and(|v| v >= p.incendio_tmax),
            format!(
                "Temperatura máxima {} °C (cuenta desde {:.0} °C)",
                n(tmax),
                p.incendio_tmax
            ),
        ),
        (
            hr_min.is_some_and(|v| v <= p.incendio_hr_min),
            format!(
                "Humedad del aire {} % (cuenta si baja de {:.0} %)",
                n(hr_min),
                p.incendio_hr_min
            ),
        ),
        (
            viento.is_some_and(|v| v >= p.incendio_viento),
            format!(
                "Viento de hasta {} km/h (cuenta desde {:.0} km/h)",
                n(viento),
                p.incendio_viento
            ),
        ),
        (
            dias_secos >= p.incendio_dias_secos,
            format!(
                "{dias_secos} días seguidos sin lluvia (cuenta desde {})",
                p.incendio_dias_secos
            ),
        ),
    ]
}

/// Regla de inundación, la misma para la condición de hoy y para los escenarios:
/// alerta desde el umbral de lluvia por hora de la zona; atención desde una fracción de ese umbral.
pub fn regla_inundacion(lluvia_1h: f64, umbral: f64, p: &Parametros) -> Nivel {
    if lluvia_1h >= umbral {
        Nivel::Alerta
    } else if lluvia_1h >= p.inundacion_atencion_fraccion * umbral {
        Nivel::Atencion
    } else {
        Nivel::Normal
    }
}

/// `2026-12-10T15:00` → `10/12 15:00`.
fn hora_corta(h: &str) -> String {
    if h.len() >= 16 {
        format!("{}/{} {}", &h[8..10], &h[5..7], &h[11..16])
    } else {
        h.to_string()
    }
}

/// Inundación: la hora más lluviosa esperada en las próximas 72 h contra el umbral de la zona.
/// NASA POWER no sirve aquí: da lluvia por día y el desborde depende de la lluvia por hora.
pub fn inundacion(
    punto: &Punto,
    om: Option<&SerieOpenMeteo>,
    enc: Encendidas,
    p: &Parametros,
) -> CondicionZona {
    let mut c = CondicionZona {
        id_zona: punto.id_zona.clone(),
        nombre_zona: punto.nombre_zona.clone(),
        amenaza: "inundacion",
        nivel: Nivel::SinDatos,
        etiqueta: etiqueta_general(Nivel::SinDatos).into(),
        resumen: "No hay datos del clima para esta zona.".into(),
        motivos: Vec::new(),
        dias: Vec::new(),
        aviso: None,
        fuentes_usadas: Vec::new(),
    };
    let Some(u) = punto.umbral_lluvia_mm_h else {
        c.aviso = Some("La zona no tiene umbral de lluvia por hora.".into());
        return c;
    };
    let serie = om.and_then(|s| {
        s.indice_ahora()
            .filter(|&i| i < s.lluvia_h.len())
            .map(|i| (s, i))
    });
    let Some((s, i)) = serie else {
        c.aviso = Some(format!(
            "La inundación necesita la lluvia por hora: {}.",
            falta("Open-Meteo", enc.open_meteo)
        ));
        return c;
    };
    let fin = (i + 72).min(s.lluvia_h.len() - 1);
    let (k, max1h) = (i + 1..=fin)
        .filter_map(|k| Some((k, s.lluvia_h[k]?)))
        .fold((i, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    c.nivel = regla_inundacion(max1h, u, p);
    c.etiqueta = etiqueta_general(c.nivel).into();
    c.fuentes_usadas.push(IdFuente::OpenMeteo);
    let cuando = if max1h > 0.0 {
        format!(" (el {})", hora_corta(&s.horas[k]))
    } else {
        String::new()
    };
    c.motivos.push(Motivo {
        texto: format!(
            "Se esperan hasta {max1h:.0} mm en una hora en los próximos 3 días{cuando}; esta zona se desborda desde {u:.0} mm/h (atención desde {:.0})",
            p.inundacion_atencion_fraccion * u
        ),
        fuente: IdFuente::OpenMeteo,
        cumple: max1h >= p.inundacion_atencion_fraccion * u,
        fecha_dato: None,
    });
    c.resumen = match c.nivel {
        Nivel::Alerta => "Se espera lluvia por encima del umbral: el cauce puede desbordarse.",
        Nivel::Atencion => "Se espera lluvia cercana al umbral: vigilar el cauce y los sumideros.",
        _ => "No se espera lluvia cercana al umbral de desborde.",
    }
    .into();
    if let Some(h) = s.indice_hoy() {
        for d in h..s.dias.len() {
            let max_dia = (0..s.lluvia_h.len())
                .filter(|&k| s.horas.get(k).is_some_and(|x| x.starts_with(&s.dias[d])))
                .filter_map(|k| s.lluvia_h[k])
                .fold(0.0, f64::max);
            let n = regla_inundacion(max_dia, u, p);
            c.dias.push(Dia {
                fecha: s.dias[d].clone(),
                nivel: n,
                texto: format!("hasta {max_dia:.0} mm en una hora"),
            });
        }
    }
    c
}

/// Un mes del calendario de lluvias.
#[derive(Debug, Clone, Serialize)]
pub struct Mes {
    /// 1 = enero.
    pub mes: u8,
    pub nombre: &'static str,
    /// Lluvia normal (mm por día) según NASA POWER desde 1981.
    pub mm_dia: f64,
    /// `lluvias` (desde el promedio del año), `seca` (menos de un tercio del promedio) o `transicion`.
    pub tipo: &'static str,
}

/// Calendario de lluvias: compara cada mes con el promedio del año. Sirve para programar obras en la temporada seca.
pub fn temporada(clima: &[f64; 12]) -> Vec<Mes> {
    const NOMBRES: [&str; 12] = [
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
    ];
    let media = clima.iter().sum::<f64>() / 12.0;
    clima
        .iter()
        .enumerate()
        .map(|(k, &v)| Mes {
            mes: k as u8 + 1,
            nombre: NOMBRES[k],
            mm_dia: v,
            tipo: if v >= media {
                "lluvias"
            } else if v < media / 3.0 {
                "seca"
            } else {
                "transicion"
            },
        })
        .collect()
}

/// Nivel de incendio según cuántas de las 5 condiciones se cumplen.
pub fn nivel_fuego(puntos: u32) -> (Nivel, &'static str) {
    match puntos {
        0 | 1 => (Nivel::Normal, "Bajo"),
        2 => (Nivel::Atencion, "Moderado"),
        3 => (Nivel::Alerta, "Alto"),
        _ => (Nivel::Alerta, "Muy alto"),
    }
}

/// Evalúa todas las zonas. `om` va alineado con `puntos`; `None` si Open-Meteo está apagada o falló.
/// De NASA POWER se usa lo que llegó: la serie diaria sirve a la ladera aunque falte la climatología.
pub fn evaluar(
    puntos: &[Punto],
    om: Option<&[SerieOpenMeteo]>,
    nasa: Option<&SerieNasa>,
    clima_nasa: Option<&[f64; 12]>,
    encendidas: Encendidas,
    p: &Parametros,
) -> Vec<CondicionZona> {
    puntos
        .iter()
        .enumerate()
        .filter_map(|(k, punto)| {
            let serie = om.and_then(|s| s.get(k));
            match punto.amenaza {
                "ladera" => Some(ladera(punto, serie, nasa, encendidas, p)),
                "incendio" => Some(incendio(punto, serie, nasa.zip(clima_nasa), encendidas, p)),
                "inundacion" => Some(inundacion(punto, serie, encendidas, p)),
                _ => None,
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

    if let Some((s, (pasada, proxima24, _, suelo_max))) =
        om.and_then(|s| resumen_open_meteo(s).map(|r| (s, r)))
    {
        usadas.push(IdFuente::OpenMeteo);
        let suelo = s
            .indice_ahora()
            .and_then(|i| s.suelo_h.get(i).copied().flatten());

        let regla = regla_ladera(proxima24, pasada, suelo_max, p);
        nivel = regla.nivel;

        motivos.push(Motivo {
            texto: format!(
                "Se esperan hasta {proxima24:.0} mm de lluvia en 24 h en los próximos 3 días (alerta desde {:.0} mm, la menor lluvia con la que hubo deslizamientos aquí)",
                p.ladera_lluvia_24h_alerta
            ),
            fuente: IdFuente::OpenMeteo,
            cumple: regla.por_lluvia_esperada,
            fecha_dato: None,
        });
        motivos.push(Motivo {
            texto: format!(
                "Llovieron {pasada:.0} mm en los últimos 3 días (atención desde {:.0} mm)",
                p.ladera_lluvia_72h_pasada_atencion
            ),
            fuente: IdFuente::OpenMeteo,
            cumple: regla.por_lluvia_pasada,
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
                cumple: regla.por_suelo,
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
                let n = regla_ladera(lluvia, 0.0, suelo_dia, p).nivel;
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
        // L5: el suelo húmedo solo cuenta si además llovió, igual que con Open-Meteo.
        let humedo = suelo.is_some_and(|v| v >= p.ladera_nasa_suelo_humedo)
            && lluvia3 >= p.ladera_lluvia_con_suelo_saturado_atencion;
        if let Some(v) = suelo {
            motivos.push(Motivo {
                texto: format!(
                    "El satélite marca la capa superficial del suelo al {:.0} % de saturación (húmedo desde {:.0} %; solo cuenta si además llovió {:.0} mm o más en 3 días)",
                    v * 100.0,
                    p.ladera_nasa_suelo_humedo * 100.0,
                    p.ladera_lluvia_con_suelo_saturado_atencion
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
    lluvia[..(hasta + 1).min(lluvia.len())]
        .iter()
        .rev()
        .take_while(|v| v.is_some_and(|x| x < limite))
        .count() as u32
}

/// Lluvia de los últimos 30 días con dato satelital, la normal para esa época y la fecha del último dato.
pub fn lluvia_del_mes(n: &SerieNasa, clima: &[f64; 12]) -> Option<(f64, f64, String)> {
    let u = n.ultimo_valido()?;
    let desde = u.saturating_sub(29);
    let llovio = suma(&n.lluvia[desde..=u]);
    let normal = clima[mes(&n.fechas[u])] * (u - desde + 1) as f64;
    Some((llovio, normal, fecha_nasa(&n.fechas[u])))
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
    let deficit = nasa.and_then(|(n, clima)| lluvia_del_mes(n, clima));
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

    let condiciones = |tmax, hr, viento, secos| condiciones_incendio(tmax, hr, viento, secos, p);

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
