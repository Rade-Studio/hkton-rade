use clima::condicion::{incendio, inundacion, ladera};
use clima::{
    Encendidas, IdFuente, Nivel, Parametros, Punto, SerieNasa, SerieOpenMeteo, catalogo,
    leer_nasa_diario, leer_open_meteo,
};
use serde_json::json;

const AHORA: &str = "2026-12-05T12:00";

fn punto(amenaza: &'static str) -> Punto {
    Punto {
        id_zona: "ZX-01".into(),
        nombre_zona: "Zona de prueba".into(),
        amenaza,
        lat: 10.97,
        lon: -74.8,
        umbral_lluvia_mm_h: Some(25.0),
    }
}

/// 10 días horarios (1 al 10 de diciembre), seco y con suelo al 20 %.
fn serie_seca() -> SerieOpenMeteo {
    let dias: Vec<String> = (1..=10).map(|d| format!("2026-12-{d:02}")).collect();
    let horas: Vec<String> = dias
        .iter()
        .flat_map(|d| (0..24).map(move |h| format!("{d}T{h:02}:00")))
        .collect();
    SerieOpenMeteo {
        ahora: AHORA.into(),
        lluvia_h: vec![Some(0.0); horas.len()],
        suelo_h: vec![Some(0.20); horas.len()],
        horas,
        lluvia_d: vec![Some(0.0); dias.len()],
        tmax_d: vec![Some(30.0); dias.len()],
        hrmin_d: vec![Some(60.0); dias.len()],
        viento_max_d: vec![Some(10.0); dias.len()],
        dias,
    }
}

fn i_ahora(s: &SerieOpenMeteo) -> usize {
    s.indice_ahora().unwrap()
}

fn nasa(suelo: f64, lluvia: f64) -> SerieNasa {
    SerieNasa {
        fechas: vec!["20261201".into(), "20261202".into(), "20261203".into()],
        lluvia: vec![Some(lluvia), Some(lluvia), Some(lluvia)],
        suelo: vec![Some(suelo), Some(suelo), Some(suelo)],
        tmax: vec![Some(30.0); 3],
        hr: vec![Some(70.0); 3],
        viento: vec![Some(2.0); 3],
    }
}

const TODAS: Encendidas = Encendidas {
    open_meteo: true,
    nasa_power: true,
};
const NINGUNA: Encendidas = Encendidas {
    open_meteo: false,
    nasa_power: false,
};

#[test]
fn ladera_seca_es_normal_y_explica_sus_tres_datos() {
    let s = serie_seca();
    let c = ladera(
        &punto("ladera"),
        Some(&s),
        None,
        TODAS,
        &Parametros::default(),
    );
    assert_eq!(c.nivel, Nivel::Normal);
    assert_eq!(c.motivos.len(), 3);
    assert!(
        c.motivos
            .iter()
            .all(|m| !m.cumple && m.fuente == IdFuente::OpenMeteo)
    );
    assert_eq!(c.dias.len(), 6, "hoy y los días siguientes del pronóstico");
}

#[test]
fn ladera_alerta_con_lluvia_esperada_desde_el_umbral() {
    let p = Parametros::default();
    for (mm, esperado) in [
        (45.0, Nivel::Alerta),
        (44.0, Nivel::Atencion),
        (25.0, Nivel::Atencion),
        (24.0, Nivel::Normal),
    ] {
        let mut s = serie_seca();
        let i = i_ahora(&s);
        for k in 1..=4 {
            s.lluvia_h[i + k] = Some(mm / 4.0);
        }
        let c = ladera(&punto("ladera"), Some(&s), None, TODAS, &p);
        assert_eq!(c.nivel, esperado, "{mm} mm en las próximas 24 h");
    }
}

#[test]
fn ladera_alerta_con_suelo_saturado_y_lluvia_reciente() {
    let p = Parametros::default();
    let mut s = serie_seca();
    let i = i_ahora(&s);
    s.suelo_h[i] = Some(0.42);
    s.lluvia_h[i - 10] = Some(20.0);
    assert_eq!(
        ladera(&punto("ladera"), Some(&s), None, TODAS, &p).nivel,
        Nivel::Alerta
    );
    s.lluvia_h[i - 10] = Some(19.0);
    assert_eq!(
        ladera(&punto("ladera"), Some(&s), None, TODAS, &p).nivel,
        Nivel::Atencion,
        "saturado pero sin lluvia suficiente"
    );
    s.lluvia_h[i - 10] = Some(9.0);
    assert_eq!(
        ladera(&punto("ladera"), Some(&s), None, TODAS, &p).nivel,
        Nivel::Normal,
        "saturado con menos de 10 mm"
    );
    s.lluvia_h[i - 10] = Some(19.0);
    s.suelo_h[i] = Some(0.39);
    assert_eq!(
        ladera(&punto("ladera"), Some(&s), None, TODAS, &p).nivel,
        Nivel::Normal,
        "no saturado"
    );
}

#[test]
fn ladera_con_suelo_humedo_pero_sin_lluvia_es_normal() {
    // Caso real del 2026-12-09: suelo al 46 % y 2 mm en 3 días en temporada seca.
    let mut s = serie_seca();
    for v in s.suelo_h.iter_mut() {
        *v = Some(0.46);
    }
    let i = i_ahora(&s);
    s.lluvia_h[i - 5] = Some(2.0);
    let c = ladera(
        &punto("ladera"),
        Some(&s),
        None,
        TODAS,
        &Parametros::default(),
    );
    assert_eq!(c.nivel, Nivel::Normal);
    assert!(c.dias.iter().all(|d| d.nivel == Nivel::Normal));
}

#[test]
fn ladera_atencion_por_lluvia_de_los_ultimos_tres_dias() {
    let mut s = serie_seca();
    let i = i_ahora(&s);
    s.lluvia_h[i - 30] = Some(40.0);
    assert_eq!(
        ladera(
            &punto("ladera"),
            Some(&s),
            None,
            TODAS,
            &Parametros::default()
        )
        .nivel,
        Nivel::Atencion
    );
    s.lluvia_h[i - 30] = None;
    s.lluvia_h[i - 80] = Some(40.0);
    assert_eq!(
        ladera(
            &punto("ladera"),
            Some(&s),
            None,
            TODAS,
            &Parametros::default()
        )
        .nivel,
        Nivel::Normal,
        "fuera de las 72 h"
    );
}

#[test]
fn ladera_sin_ninguna_fuente_dice_que_estan_apagadas() {
    let c = ladera(
        &punto("ladera"),
        None,
        None,
        NINGUNA,
        &Parametros::default(),
    );
    assert_eq!(c.nivel, Nivel::SinDatos);
    let aviso = c.aviso.unwrap();
    assert!(
        aviso.contains("Open-Meteo está apagada") && aviso.contains("NASA POWER está apagada"),
        "{aviso}"
    );
    assert!(c.dias.is_empty() && c.fuentes_usadas.is_empty());
}

#[test]
fn ladera_solo_con_satelite_usa_nasa_y_avisa_la_fecha() {
    let enc = Encendidas {
        open_meteo: false,
        nasa_power: true,
    };
    let p = Parametros::default();
    // L5: el suelo húmedo (80 %) solo cuenta con lluvia: 3 mm en 3 días es normal, 12 mm es atención.
    let seco = ladera(&punto("ladera"), None, Some(&nasa(0.80, 1.0)), enc, &p);
    assert_eq!(seco.nivel, Nivel::Normal);
    let n = nasa(0.80, 4.0);
    let c = ladera(&punto("ladera"), None, Some(&n), enc, &p);
    assert_eq!(c.nivel, Nivel::Atencion);
    assert_eq!(c.fuentes_usadas, [IdFuente::NasaPower]);
    assert!(c.aviso.unwrap().contains("2026-12-03"));
    assert!(
        c.motivos
            .iter()
            .all(|m| m.fuente == IdFuente::NasaPower
                && m.fecha_dato.as_deref() == Some("2026-12-03"))
    );
}

#[test]
fn ladera_con_suelo_humedo_en_open_meteo_y_nasa_pero_sin_lluvia_es_normal() {
    let mut s = serie_seca();
    for v in s.suelo_h.iter_mut() {
        *v = Some(0.46);
    }
    let n = nasa(0.75, 0.0);
    let c = ladera(
        &punto("ladera"),
        Some(&s),
        Some(&n),
        TODAS,
        &Parametros::default(),
    );
    assert_eq!(c.nivel, Nivel::Normal);
}

#[test]
fn ladera_open_meteo_sin_respuesta_no_dice_apagada() {
    let c = ladera(&punto("ladera"), None, None, TODAS, &Parametros::default());
    assert!(c.aviso.unwrap().contains("Open-Meteo no respondió"));
}

#[test]
fn incendio_cuenta_condiciones_y_pone_nivel() {
    let p = Parametros::default();
    let mut s = serie_seca();
    let h = s.indice_hoy().unwrap();
    // 4 días con lluvia al inicio: los días secos hasta hoy son menos de 10.
    s.lluvia_d[0] = Some(5.0);
    assert_eq!(
        incendio(&punto("incendio"), Some(&s), None, TODAS, &p).etiqueta,
        "Bajo"
    );
    s.tmax_d[h] = Some(33.0);
    s.hrmin_d[h] = Some(45.0);
    let c = incendio(&punto("incendio"), Some(&s), None, TODAS, &p);
    assert_eq!(
        (c.nivel, c.etiqueta.as_str()),
        (Nivel::Atencion, "Moderado")
    );
    s.viento_max_d[h] = Some(20.0);
    let c = incendio(&punto("incendio"), Some(&s), None, TODAS, &p);
    assert_eq!((c.nivel, c.etiqueta.as_str()), (Nivel::Alerta, "Alto"));
    assert_eq!(c.motivos.iter().filter(|m| m.cumple).count(), 3);
}

#[test]
fn incendio_dias_secos_desde_el_umbral() {
    let p = Parametros::default();
    let mut s = serie_seca(); // todo seco: 5 días hasta hoy (1 al 5 de diciembre)
    let c = incendio(&punto("incendio"), Some(&s), None, TODAS, &p);
    assert!(
        c.motivos
            .iter()
            .any(|m| m.texto.starts_with("5 días seguidos") && !m.cumple)
    );
    // el día 10 del pronóstico ya lleva 10 días secos
    assert!(c.dias.last().unwrap().texto.contains("1 de 5"));
    s.lluvia_d[0] = Some(3.0);
    let c = incendio(&punto("incendio"), Some(&s), None, TODAS, &p);
    assert!(
        c.dias.last().unwrap().texto.contains("0 de 5"),
        "con lluvia el día 1 solo hay 9 días secos al día 10"
    );
}

#[test]
fn incendio_mes_seco_segun_nasa_suma_una_condicion() {
    let p = Parametros::default();
    let s = serie_seca();
    let clima = [5.0; 12];
    let seca = nasa(0.3, 0.0);
    let c = incendio(
        &punto("incendio"),
        Some(&s),
        Some((&seca, &clima)),
        TODAS,
        &p,
    );
    let m = c
        .motivos
        .iter()
        .find(|m| m.fuente == IdFuente::NasaPower)
        .unwrap();
    assert!(m.cumple && m.fecha_dato.as_deref() == Some("2026-12-03"));
    let normal = nasa(0.3, 5.0);
    let c = incendio(
        &punto("incendio"),
        Some(&s),
        Some((&normal, &clima)),
        TODAS,
        &p,
    );
    assert!(
        !c.motivos
            .iter()
            .find(|m| m.fuente == IdFuente::NasaPower)
            .unwrap()
            .cumple
    );
}

#[test]
fn incendio_sin_fuentes_y_sin_nasa() {
    let c = incendio(
        &punto("incendio"),
        None,
        None,
        NINGUNA,
        &Parametros::default(),
    );
    assert_eq!(c.nivel, Nivel::SinDatos);
    let s = serie_seca();
    let enc = Encendidas {
        open_meteo: true,
        nasa_power: false,
    };
    let c = incendio(
        &punto("incendio"),
        Some(&s),
        None,
        enc,
        &Parametros::default(),
    );
    assert!(c.aviso.unwrap().contains("NASA POWER está apagada"));
}

#[test]
fn lectura_de_errores_y_datos_faltantes() {
    assert!(
        leer_open_meteo(&json!({"error": true, "reason": "Latitude must be in range"})).is_err()
    );
    let n = leer_nasa_diario(&json!({"properties": {"parameter": {
        "PRECTOTCORR": {"20261201": 2.0, "20261202": -999.0},
        "GWETTOP": {"20261201": 0.5, "20261202": -999.0}
    }}}))
    .unwrap();
    assert_eq!(n.lluvia, [Some(2.0), None]);
    assert_eq!(n.ultimo_valido(), Some(0));
}

#[test]
fn catalogo_refleja_interruptores_y_el_sample_no_se_apaga() {
    let c = catalogo(Encendidas {
        open_meteo: false,
        nasa_power: true,
    });
    let estado = |id| c.iter().find(|f| f.id == id).unwrap();
    assert!(!estado(IdFuente::Sample).se_puede_apagar && estado(IdFuente::Sample).encendida);
    assert_eq!(estado(IdFuente::OpenMeteo).estado, "apagada");
    assert_eq!(estado(IdFuente::NasaPower).estado, "ok");
    assert!(c.iter().all(|f| !f.cita.is_empty() && !f.aporta.is_empty()));
}

#[test]
fn umbral_de_ladera_sale_de_las_emergencias_del_sample() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/sample_datos_reto_prevencion");
    let (datos, _) = riesgo::limpiar(riesgo::cargar(&dir).unwrap());
    assert_eq!(
        Parametros::default()
            .con_eventos(&datos)
            .ladera_lluvia_24h_alerta,
        45.0
    );
    let pts = clima::puntos(&datos);
    assert_eq!(pts.iter().filter(|p| p.amenaza == "ladera").count(), 5);
    assert_eq!(pts.iter().filter(|p| p.amenaza == "incendio").count(), 2);
}

#[test]
fn series_vacias_o_cortas_no_rompen_el_calculo() {
    // Si Open-Meteo deja de enviar una variable, llega vacía; el cálculo sigue sin entrar en pánico.
    let mut s = serie_seca();
    s.suelo_h.clear();
    s.lluvia_d.truncate(2);
    let p = Parametros::default();
    assert_eq!(
        ladera(&punto("ladera"), Some(&s), None, TODAS, &p).nivel,
        Nivel::Normal,
        "sin humedad del suelo se calcula con la lluvia"
    );
    let _ = incendio(&punto("incendio"), Some(&s), None, TODAS, &p);
    assert!(clima::escenario::clima_api(&s, None, &p).is_none());
    s.lluvia_h.clear();
    assert_eq!(
        ladera(&punto("ladera"), Some(&s), None, TODAS, &p).nivel,
        Nivel::SinDatos
    );
}

#[test]
fn inundacion_desde_el_umbral_de_la_zona_en_las_proximas_72_horas() {
    let p = Parametros::default();
    // umbral 25 mm/h: alerta desde 25, atención desde 17,5
    for (mm, nivel) in [
        (25.0, Nivel::Alerta),
        (24.9, Nivel::Atencion),
        (17.5, Nivel::Atencion),
        (17.4, Nivel::Normal),
    ] {
        let mut s = serie_seca();
        let i = i_ahora(&s);
        s.lluvia_h[i + 30] = Some(mm);
        let c = inundacion(&punto("inundacion"), Some(&s), TODAS, &p);
        assert_eq!(c.nivel, nivel, "{mm} mm en una hora");
        assert!(c.motivos[0].texto.contains("desde 25 mm/h"));
    }
    let mut s = serie_seca();
    let i = i_ahora(&s);
    s.lluvia_h[i + 73] = Some(40.0);
    assert_eq!(
        inundacion(&punto("inundacion"), Some(&s), TODAS, &p).nivel,
        Nivel::Normal,
        "fuera de las 72 h"
    );
    s.lluvia_h[i] = Some(40.0);
    assert_eq!(
        inundacion(&punto("inundacion"), Some(&s), TODAS, &p).nivel,
        Nivel::Normal,
        "la hora actual ya pasó"
    );
}

#[test]
fn inundacion_dias_y_fuente_apagada() {
    let p = Parametros::default();
    let mut s = serie_seca();
    let h = s.indice_hoy().unwrap();
    let k = s
        .horas
        .iter()
        .position(|x| x == &format!("{}T15:00", s.dias[h + 2]))
        .unwrap();
    s.lluvia_h[k] = Some(30.0);
    let c = inundacion(&punto("inundacion"), Some(&s), TODAS, &p);
    assert_eq!(c.dias[2].nivel, Nivel::Alerta);
    assert_eq!(c.dias[0].nivel, Nivel::Normal);
    let c = inundacion(
        &punto("inundacion"),
        None,
        Encendidas {
            open_meteo: false,
            nasa_power: true,
        },
        &p,
    );
    assert_eq!(c.nivel, Nivel::SinDatos);
    assert!(c.aviso.unwrap().contains("Open-Meteo está apagada"));
}

#[test]
fn calendario_de_lluvias_con_la_climatologia_real() {
    // NASA POWER, Barranquilla, mm por día de enero a diciembre.
    let clima = [
        0.05, 0.07, 0.2, 1.28, 4.88, 3.69, 3.86, 4.17, 5.59, 7.09, 4.76, 1.19,
    ];
    let t = clima::temporada(&clima);
    let tipo = |m: usize| t[m - 1].tipo;
    assert_eq!([tipo(1), tipo(2), tipo(3)], ["seca"; 3]);
    assert_eq!([tipo(4), tipo(12)], ["transicion"; 2]);
    assert!((5..=11).all(|m| tipo(m) == "lluvias"));
    assert_eq!(t[9].nombre, "oct");
}

#[test]
fn dias_secos_con_serie_diaria_vacia_no_entra_en_panico() {
    let mut s = serie_seca();
    s.lluvia_d.clear();
    let p = Parametros::default();
    let c = incendio(&punto("incendio"), Some(&s), None, TODAS, &p);
    assert!(
        c.motivos
            .iter()
            .any(|m| m.texto.starts_with("0 días seguidos sin lluvia") && !m.cumple),
        "sin serie diaria se cuentan 0 días secos: {:?}",
        c.motivos
    );
}
