use app::models::{Rol, User};
use laravel::testing::prelude::*;
use serde_json::Value;

const LIENZO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../design/panel-funcionario/01-mapa-al-centro.html"
);

#[laravel::test]
async fn planeacion_recibe_los_mismos_datos_que_el_lienzo(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    let response = app.get("/api/panel").acting_as(&user).await;
    response.assert_ok();

    let esperado = data_del_lienzo();
    assert_eq!(esperado.as_object().map(|d| d.len()), Some(18));
    assert_eq!(esperado["inm"].as_array().map(Vec::len), Some(910));
    let mut real = response.json();
    for i in real["inm"].as_array_mut().unwrap() {
        // La clave de la visita (S5) no existe en el lienzo...
        assert!(i.as_object_mut().unwrap().remove("cl").is_some());
        quitar(i, &["lon", "lat"]);
    }
    // Las coordenadas para MapLibre y el clima público llegaron después del lienzo...
    quitar(&mut real, &["clima"]);
    for z in real["zonas"].as_object_mut().unwrap().values_mut() {
        // `mp` (puntaje medio) llegó con el diseño «Plancha».
        quitar(z, &["geo", "mp"]);
    }
    for b in real["barrios"].as_array_mut().unwrap() {
        quitar(b, &["lon", "lat"]);
    }
    for e in real["est"].as_array_mut().unwrap() {
        // Las estaciones son infraestructura pública: llevan lon/lat para MapLibre.
        assert!(
            e["lon"].as_f64().is_some_and(|x| (-75.0..-74.0).contains(&x)),
            "estación sin lon"
        );
        assert!(
            e["lat"].as_f64().is_some_and(|y| (10.0..11.5).contains(&y)),
            "estación sin lat"
        );
        quitar(e, &["lon", "lat"]);
    }
    let mut diferencias = Vec::new();
    comparar("DATA", &esperado, &real, &mut diferencias);

    assert!(
        diferencias.is_empty(),
        "{} diferencias con el lienzo:\n{}",
        diferencias.len(),
        diferencias.iter().take(30).cloned().collect::<Vec<_>>().join("\n")
    );

    Ok(())
}

fn quitar(objeto: &mut Value, claves: &[&str]) {
    let objeto = objeto.as_object_mut().unwrap();
    for clave in claves {
        objeto.remove(*clave);
    }
}

fn data_del_lienzo() -> Value {
    let html = std::fs::read_to_string(LIENZO).expect("no se pudo leer el lienzo");
    let inicio = html.find("const D=").expect("el lienzo no trae `const D=`") + "const D=".len();

    serde_json::Deserializer::from_str(&html[inicio..])
        .into_iter::<Value>()
        .next()
        .expect("DATA vacío")
        .expect("DATA no es JSON")
}

fn comparar(ruta: &str, esperado: &Value, real: &Value, diferencias: &mut Vec<String>) {
    match (esperado, real) {
        (Value::Object(e), Value::Object(r)) => {
            for clave in e.keys().filter(|k| !r.contains_key(*k)) {
                diferencias.push(format!("{ruta}.{clave}: falta"));
            }
            for clave in r.keys().filter(|k| !e.contains_key(*k)) {
                diferencias.push(format!("{ruta}.{clave}: sobra"));
            }
            for (clave, v) in e {
                if let Some(w) = r.get(clave) {
                    comparar(&format!("{ruta}.{clave}"), v, w, diferencias);
                }
            }
        }
        (Value::Array(e), Value::Array(r)) => {
            if e.len() != r.len() {
                diferencias.push(format!("{ruta}: {} elementos, se esperaban {}", r.len(), e.len()));
            }
            for (k, (v, w)) in e.iter().zip(r).enumerate() {
                comparar(&format!("{ruta}[{k}]"), v, w, diferencias);
            }
        }
        (Value::Number(e), Value::Number(r)) => {
            let (e, r) = (e.as_f64().unwrap_or(f64::NAN), r.as_f64().unwrap_or(f64::NAN));
            if (e - r).abs() > 1e-6 * e.abs().max(1.0) {
                diferencias.push(format!("{ruta}: {r}, se esperaba {e}"));
            }
        }
        _ if esperado != real => {
            let corto = |v: &Value| v.to_string().chars().take(120).collect::<String>();
            diferencias.push(format!("{ruta}: {}, se esperaba {}", corto(real), corto(esperado)));
        }
        _ => {}
    }
}

fn app_sin_datos() -> Application {
    app::testing::configure()
        .with_env("PANEL_DATOS", "/no/existe/sample")
        .create()
}

#[laravel::test(app = app_sin_datos)]
async fn si_los_datos_no_cargan_responde_500_en_json(app: Application) {
    let response = app.get("/api/panel").await;

    response.assert_status(500);
    assert_eq!(
        response.json(),
        json!({ "message": "No se pudieron cargar los datos del panel. Revisa PANEL_DATOS, PANEL_CLIMA y PANEL_OSM." })
    );
}

#[test]
fn las_rutas_por_defecto_no_dependen_del_directorio_de_trabajo() {
    let config = app::config::panel::PanelConfig {
        datos: None,
        clima: None,
        osm: None,
        cargas: None,
    };

    for ruta in [config.ruta_datos(), config.ruta_clima(), config.ruta_osm()] {
        assert!(ruta.is_absolute(), "ruta relativa: {}", ruta.display());
        assert!(ruta.exists(), "no existe: {}", ruta.display());
    }

    let propia = app::config::panel::PanelConfig {
        datos: Some("otra/carpeta".into()),
        clima: None,
        osm: None,
        cargas: None,
    };
    assert_eq!(propia.ruta_datos(), std::path::Path::new("otra/carpeta"));
}
