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
    let mut diferencias = Vec::new();
    comparar("DATA", &esperado, &response.json(), &mut diferencias);

    assert!(
        diferencias.is_empty(),
        "{} diferencias con el lienzo:\n{}",
        diferencias.len(),
        diferencias.iter().take(30).cloned().collect::<Vec<_>>().join("\n")
    );

    Ok(())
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
