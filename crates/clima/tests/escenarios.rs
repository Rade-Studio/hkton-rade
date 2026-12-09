use clima::escenario::{self, Clima};
use clima::{Nivel, Parametros, puntos};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/sample_datos_reto_prevencion")
}

struct Base {
    pts: Vec<clima::Punto>,
    umbrales: BTreeMap<String, f64>,
    expuestos: BTreeMap<String, escenario::Expuestos>,
    p: Parametros,
}

fn base() -> Base {
    let (datos, _) = riesgo::limpiar(riesgo::cargar(&dir()).unwrap());
    let resultados = riesgo::puntuar(&datos, &riesgo::Pesos::default());
    Base {
        pts: puntos(&datos),
        umbrales: escenario::umbrales(&datos),
        expuestos: escenario::expuestos(&datos, &resultados),
        p: Parametros::default().con_eventos(&datos),
    }
}

fn una(b: &Base, zona: &str, c: Clima) -> escenario::ResultadoZona {
    let r = escenario::simular(
        &b.pts,
        &b.umbrales,
        &BTreeMap::from([(zona.to_string(), c)]),
        &b.expuestos,
        &b.p,
    );
    assert_eq!(r.len(), 1, "solo la zona con entrada");
    r.into_iter().next().unwrap()
}

#[test]
fn expuestos_cuadran_con_el_modelo() {
    let b = base();
    let e = b.expuestos.values();
    assert_eq!(e.clone().map(|z| z.inmuebles).sum::<usize>(), 910);
    assert_eq!(e.clone().map(|z| z.personas).sum::<u32>(), 4560);
    assert_eq!(e.clone().map(|z| z.criticos).sum::<usize>(), 88);
    assert_eq!(e.clone().map(|z| z.hogares).sum::<usize>(), 1220);
    assert_eq!(e.map(|z| z.hogares_con_consentimiento).sum::<usize>(), 992);
    assert_eq!(
        b.pts.iter().filter(|p| p.amenaza == "inundacion").count(),
        7
    );
}

#[test]
fn inundacion_desde_el_umbral_de_la_zona() {
    let b = base();
    // ZI-06 se desborda desde 25 mm/h; atención desde el 70 % (17,5 mm/h).
    for (mm, nivel) in [
        (25.0, Nivel::Alerta),
        (24.9, Nivel::Atencion),
        (17.5, Nivel::Atencion),
        (17.4, Nivel::Normal),
    ] {
        let r = una(
            &b,
            "ZI-06",
            Clima {
                lluvia_1h: mm,
                ..Clima::default()
            },
        );
        assert_eq!(r.nivel, nivel, "{mm} mm/h");
        assert!(r.motivo.contains("desde 25 mm/h"));
    }
}

#[test]
fn solo_la_alerta_escribe_a_los_hogares_con_consentimiento() {
    let b = base();
    let alerta = una(
        &b,
        "ZI-06",
        Clima {
            lluvia_1h: 30.0,
            ..Clima::default()
        },
    );
    assert_eq!(
        alerta.hogares_con_mensaje,
        alerta.expuestos.hogares_con_consentimiento
    );
    assert!(
        alerta.hogares_con_mensaje < alerta.expuestos.hogares,
        "no a todos los hogares"
    );
    assert!(alerta.alerta_general);
    let atencion = una(
        &b,
        "ZI-06",
        Clima {
            lluvia_1h: 20.0,
            ..Clima::default()
        },
    );
    assert_eq!(atencion.hogares_con_mensaje, 0);
    assert!(
        atencion.alerta_general,
        "la alerta general por zona no necesita consentimiento"
    );
    let normal = una(&b, "ZI-06", Clima::default());
    assert!(!normal.alerta_general && normal.hogares_con_mensaje == 0);
}

#[test]
fn ladera_manual_usa_la_misma_regla_que_la_condicion_de_hoy() {
    let b = base();
    let r = una(
        &b,
        "ZD-01",
        Clima {
            lluvia_24h: 60.0,
            ..Clima::default()
        },
    );
    assert_eq!(r.nivel, Nivel::Alerta);
    assert_eq!(r.expuestos.inmuebles, 70);
    let r = una(
        &b,
        "ZD-01",
        Clima {
            lluvia_24h: 44.0,
            ..Clima::default()
        },
    );
    assert_eq!(r.nivel, Nivel::Atencion);
    let r = una(
        &b,
        "ZD-01",
        Clima {
            lluvia_24h: 5.0,
            lluvia_72h_pasada: 20.0,
            suelo: Some(0.42),
            ..Clima::default()
        },
    );
    assert_eq!(r.nivel, Nivel::Alerta, "suelo saturado y 20 mm en 3 días");
}

#[test]
fn incendio_sin_temperatura_queda_sin_datos_y_con_ella_cuenta_condiciones() {
    let b = base();
    let r = una(&b, "ZF-01", Clima::default());
    assert_eq!(r.nivel, Nivel::SinDatos);
    assert!(r.motivo.contains("no trae temperatura"));
    let seco = Clima {
        tmax: Some(35.0),
        hr_min: Some(40.0),
        viento: Some(25.0),
        dias_secos: 12,
        mes_seco: Some(true),
        ..Clima::default()
    };
    let r = una(&b, "ZF-01", seco);
    assert_eq!((r.nivel, r.etiqueta.as_str()), (Nivel::Alerta, "Muy alto"));
    assert!(r.motivo.starts_with("Se cumplen 5 de 5"));
}

#[test]
fn archivo_toma_la_lluvia_de_la_estacion_de_cada_zona() {
    let c = escenario::clima_archivo(&dir(), "2026-09-20 13:00").unwrap();
    assert_eq!(c.len(), 14, "las 4 estaciones cubren las 14 zonas");
    for z in ["ZI-06", "ZI-07", "ZF-02"] {
        assert_eq!(c[z].lluvia_1h, 47.0, "{z} la cubre EST-04");
    }
    assert!(c["ZI-06"].lluvia_24h >= 47.0);
    assert!(c["ZF-02"].tmax.is_none(), "el archivo no trae temperatura");
    let b = base();
    let r = escenario::simular(&b.pts, &b.umbrales, &c, &b.expuestos, &b.p);
    let alerta: Vec<&str> = r
        .iter()
        .filter(|z| z.nivel == Nivel::Alerta)
        .map(|z| z.id_zona.as_str())
        .collect();
    assert_eq!(alerta, ["ZI-06", "ZI-07"]);
    assert_eq!(r.iter().map(|z| z.hogares_con_mensaje).sum::<usize>(), 118);
}

#[test]
fn archivo_con_una_hora_que_no_existe_da_error() {
    let e = escenario::clima_archivo(&dir(), "2026-10-01 00:00").unwrap_err();
    assert!(e.to_string().contains("no está en el archivo"));
}

/// El motivo de incendio en Escenarios es el texto corto del lienzo (S5, T9):
/// mismas palabras, orden y separadores que `simular` en scripts/design/generar_artboards.py.
#[test]
fn motivo_de_incendio_es_el_texto_corto_del_lienzo() {
    let b = base();
    let fuego = |tmax: f64, hr: f64, viento: f64, dias_secos: u32, mes: Option<bool>| {
        una(
            &b,
            "ZF-01",
            Clima {
                tmax: Some(tmax),
                hr_min: Some(hr),
                viento: Some(viento),
                dias_secos,
                mes_seco: mes,
                ..Clima::default()
            },
        )
        .motivo
    };
    let casos = [
        (
            fuego(20.0, 80.0, 5.0, 0, None),
            "Se cumplen 0 de 5 condiciones de incendio",
        ),
        (
            fuego(20.0, 80.0, 5.0, 0, Some(false)),
            "Se cumplen 0 de 5 condiciones de incendio",
        ),
        (
            fuego(20.0, 80.0, 40.0, 0, None),
            "Se cumplen 1 de 5 condiciones de incendio: viento 40 km/h",
        ),
        (
            fuego(20.0, 80.0, 40.0, 25, None),
            "Se cumplen 2 de 5 condiciones de incendio: viento 40 km/h, 25 días sin lluvia",
        ),
        (
            fuego(20.0, 80.0, 5.0, 0, Some(true)),
            "Se cumplen 1 de 5 condiciones de incendio: mes más seco de lo normal",
        ),
        (
            fuego(34.6, 40.2, 25.0, 12, Some(true)),
            "Se cumplen 5 de 5 condiciones de incendio: temperatura 35 °C, humedad del aire 40 %, viento 25 km/h, 12 días sin lluvia, mes más seco de lo normal",
        ),
    ];
    for (real, lienzo) in casos {
        assert_eq!(real, lienzo);
    }
}
