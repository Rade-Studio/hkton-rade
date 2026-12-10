use app::models::{Rol, User};
use app::services::panel::Panel;
use laravel::testing::prelude::*;
use serde_json::{Map, Value};

const CLAVES_PUBLICO: [&str; 9] = [
    "barrios", "base", "clima", "fichas", "fil", "pca", "umbrales", "vb", "zonas",
];

fn claves(datos: &Value) -> Vec<&str> {
    let mut claves: Vec<&str> = datos.as_object().unwrap().keys().map(String::as_str).collect();
    claves.sort();
    claves
}

fn assert_solo_agregados(datos: &Value) {
    assert_eq!(claves(datos), CLAVES_PUBLICO);

    let texto = datos.to_string();
    for prohibido in [
        "INM-",
        "HOG-",
        "telefono",
        "canal_contacto",
        "jefe_hogar",
        "\"hog\"",
        "\"acep\"",
    ] {
        assert!(!texto.contains(prohibido), "la vista pública contiene {prohibido}");
    }

    for zona in datos["zonas"].as_object().unwrap().values() {
        assert!(zona.get("hog").is_none() && zona.get("per").is_none());
    }
    for barrio in datos["barrios"].as_array().unwrap() {
        if let Some(n) = barrio["n"].as_u64() {
            assert!(n >= 5, "barrio con menos de 5 viviendas expuesto: {barrio}");
        } else {
            assert!(barrio["pca"].is_null());
            assert!(
                barrio.get("lon").is_none() && barrio.get("lat").is_none(),
                "barrio oculto con coordenadas: {barrio}"
            );
        }
    }
    assert_sin_coordenadas_fuera_de_zonas_y_barrios(datos);
}

/// Solo `zonas[].geo` y los barrios publicados llevan coordenadas en la vista pública.
fn assert_sin_coordenadas_fuera_de_zonas_y_barrios(datos: &Value) {
    let mut resto = datos.clone();
    for zona in resto["zonas"].as_object_mut().unwrap().values_mut() {
        zona.as_object_mut().unwrap().remove("geo");
    }
    for barrio in resto["barrios"].as_array_mut().unwrap() {
        if barrio["n"].is_u64() {
            let b = barrio.as_object_mut().unwrap();
            b.remove("lon");
            b.remove("lat");
        }
    }
    let texto = resto.to_string();
    for clave in ["\"lon\"", "\"lat\"", "\"coordinates\""] {
        assert!(
            !texto.contains(clave),
            "la vista pública trae {clave} fuera de zonas y barrios"
        );
    }
}

#[laravel::test]
async fn sin_sesion_solo_llegan_agregados(app: Application) {
    let response = app.get("/api/panel").await;

    response.assert_ok();
    assert_solo_agregados(&response.json());
}

#[test]
fn los_barrios_con_menos_de_5_viviendas_se_ocultan_al_publico() {
    let panel = Panel::desde(json!({
        "barrios": [
            { "b": "Grande", "n": 40, "pca": 30, "z": ["ZI-01"], "loc": null },
            { "b": "Pequeño", "n": 3, "pca": 67, "z": ["ZI-01"], "loc": null },
        ],
    }));

    assert_eq!(
        panel.vista(Rol::Publico)["barrios"],
        json!([
            { "b": "Grande", "n": null, "pca": null, "z": ["ZI-01"], "loc": null },
            { "b": "Pequeño", "n": null, "pca": null, "z": ["ZI-01"], "loc": null },
        ])
    );
    assert_eq!(panel.vista(Rol::Planeacion)["barrios"][1]["n"], 3);
}

#[laravel::test]
async fn el_rol_publico_con_sesion_tampoco_recibe_inmuebles(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Publico).create().await?;

    let response = app.get("/api/panel").acting_as(&user).await;

    response.assert_ok();
    assert_solo_agregados(&response.json());

    Ok(())
}

#[laravel::test]
async fn sin_sesion_no_se_puede_ver_como_planeacion_ni_campo(app: Application) {
    app.get("/api/panel?ver=planeacion").await.assert_forbidden();
    app.get("/api/panel?ver=campo").await.assert_forbidden();
}

#[laravel::test]
async fn campo_recibe_lo_de_las_visitas_con_conteos_de_personas(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Campo).create().await?;

    let response = app.get("/api/panel").acting_as(&user).await;
    response.assert_ok();
    let datos = response.json();

    assert_eq!(
        claves(&datos),
        [
            "base", "clima", "fichas", "fil", "inm", "od", "op", "umbrales", "vb", "zonas"
        ]
    );
    let inmueble = &datos["inm"][0];
    // Campo ve cuántas personas hay (solo conteos) para preparar la visita, y la ficha del diseño
    // (aportes, componentes y nivel con plan), que son salidas del modelo.
    for campo in [
        "id", "x", "y", "lon", "lat", "n", "p", "pr", "z", "v", "q", "dir", "pe", "m5", "ma", "di", "ap", "c", "np",
        "pp",
    ] {
        assert!(inmueble.get(campo).is_some(), "falta {campo}");
    }
    assert_eq!(inmueble["c"].as_array().map(Vec::len), Some(4));
    let texto = datos.to_string();
    for prohibido in ["HOG-", "telefono", "canal_contacto", "jefe_hogar", "\"sexo", "\"edad"] {
        assert!(!texto.contains(prohibido), "campo recibe {prohibido}");
    }
    assert_eq!(datos["clima"].as_object().map(Map::len), Some(4));
    for (id, c) in datos["clima"]["11"].as_object().unwrap() {
        assert!(
            datos["zonas"].get(id).is_some(),
            "clima de una zona que no existe: {id}"
        );
        assert!(c["nivel"].is_string() && c["motivo"].is_string(), "{id}: {c}");
    }

    app.get("/api/panel?ver=planeacion")
        .acting_as(&user)
        .await
        .assert_forbidden();

    let publico = app.get("/api/panel?ver=publico").acting_as(&user).await;
    publico.assert_ok();
    assert_solo_agregados(&publico.json());

    Ok(())
}

#[laravel::test]
async fn planeacion_puede_ver_como_campo_y_ciudadania(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    let completo = app.get("/api/panel").acting_as(&user).await;
    completo.assert_ok();
    assert!(completo.json().get("plan").is_some());
    assert!(completo.json().get("cal").is_some());

    let campo = app.get("/api/panel?ver=campo").acting_as(&user).await;
    campo.assert_ok();
    assert!(campo.json().get("plan").is_none());
    assert!(campo.json()["inm"][0].get("pe").is_some());
    assert!(campo.json()["inm"][0].get("ap").is_some());

    let publico = app.get("/api/panel?ver=publico").acting_as(&user).await;
    publico.assert_ok();
    assert_solo_agregados(&publico.json());

    Ok(())
}

fn ocultos_recuperables(vista: &Value, completo: &Value) -> Vec<String> {
    let mut recuperables = Vec::new();
    for (id, zona) in vista["zonas"].as_object().unwrap() {
        let en_zona = |b: &&Value| b["z"].as_array().unwrap().iter().any(|z| z == id);
        let publicados: u64 = vista["barrios"]
            .as_array()
            .unwrap()
            .iter()
            .filter(en_zona)
            .filter_map(|b| b["n"].as_u64())
            .sum();
        let Some(resto) = zona["inm"].as_u64().unwrap().checked_sub(publicados) else {
            continue;
        };
        for (b, original) in vista["barrios"]
            .as_array()
            .unwrap()
            .iter()
            .zip(completo["barrios"].as_array().unwrap())
        {
            if en_zona(&b) && b["n"].is_null() && original["n"].as_u64() == Some(resto) {
                recuperables.push(format!("{id}: {}", b["b"]));
            }
        }
    }
    recuperables
}

#[test]
fn ningun_barrio_oculto_se_recupera_restando_del_total_de_la_zona() {
    let completo = json!({
        "zonas": {
            "ZI-01": { "nom": "Uno", "inm": 50 },
            "ZI-02": { "nom": "Dos", "inm": 43 },
            "ZI-03": { "nom": "Tres", "inm": 62 },
        },
        "barrios": [
            { "b": "Grande", "n": 40, "pca": 30, "z": ["ZI-01"], "loc": null },
            { "b": "Mediano", "n": 7, "pca": 20, "z": ["ZI-01"], "loc": null },
            { "b": "Pequeño", "n": 3, "pca": 67, "z": ["ZI-01"], "loc": null },
            { "b": "Compartido", "n": 4, "pca": 50, "z": ["ZI-02", "ZI-03"], "loc": null },
            { "b": "Ancho", "n": 30, "pca": 10, "z": ["ZI-02"], "loc": null },
            { "b": "Angosto", "n": 9, "pca": 10, "z": ["ZI-02"], "loc": null },
            { "b": "Lejano", "n": 50, "pca": 10, "z": ["ZI-03"], "loc": null },
            { "b": "Vecino", "n": 8, "pca": 10, "z": ["ZI-03"], "loc": null },
        ],
    });
    let panel = Panel::desde(completo.clone());
    let vista = panel.vista(Rol::Publico);

    assert_eq!(ocultos_recuperables(&vista, &completo), Vec::<String>::new());
    let ocultos: Vec<&str> = vista["barrios"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|b| b["n"].is_null())
        .map(|b| b["b"].as_str().unwrap())
        .collect();
    assert_eq!(ocultos, ["Mediano", "Pequeño", "Compartido", "Angosto", "Vecino"]);
    assert_eq!(vista["barrios"][0]["n"], 40);
}

#[laravel::test]
async fn en_los_datos_reales_tampoco_se_recupera_un_barrio_oculto(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;
    let completo = app.get("/api/panel").acting_as(&user).await.json();
    let publico = app.get("/api/panel").await.json();

    assert_eq!(ocultos_recuperables(&publico, &completo), Vec::<String>::new());

    Ok(())
}

#[laravel::test]
async fn el_publico_recibe_coordenadas_solo_agregadas(app: Application) {
    let datos = app.get("/api/panel").await.json();

    assert!(datos.get("inm").is_none());
    let zonas = datos["zonas"].as_object().unwrap();
    for (id, zona) in zonas {
        let geo = &zona["geo"];
        assert_eq!(geo["type"], "FeatureCollection", "{id} sin geo");
        let niveles: Vec<&str> = geo["features"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|f| f["properties"]["nivel"].as_str())
            .collect();
        assert!(
            niveles.contains(&"alta") && niveles.contains(&"media"),
            "{id}: {niveles:?}"
        );
        let tiene_cauce = geo["features"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["properties"]["elemento"] == "cauce" && f["geometry"]["type"] == "LineString");
        // Solo las zonas de inundación tienen cauce en el sample...
        assert_eq!(tiene_cauce, id.starts_with("ZI-"), "{id}: cauce");
        let primero = &geo["features"][0]["geometry"]["coordinates"][0][0];
        assert!(en_la_ciudad(primero[0].as_f64().unwrap(), primero[1].as_f64().unwrap()));
    }

    let barrios = datos["barrios"].as_array().unwrap();
    let publicados: Vec<&Value> = barrios.iter().filter(|b| b["n"].is_u64()).collect();
    assert!(!publicados.is_empty());
    for b in publicados {
        assert!(
            en_la_ciudad(b["lon"].as_f64().unwrap(), b["lat"].as_f64().unwrap()),
            "{b}"
        );
    }

    let clima = datos["clima"].as_object().unwrap();
    let mut variantes: Vec<&str> = clima.keys().map(String::as_str).collect();
    variantes.sort();
    assert_eq!(variantes, ["00", "01", "10", "11"]);
    for por_zona in clima.values() {
        for (id, c) in por_zona.as_object().unwrap() {
            assert!(zonas.contains_key(id), "clima de una zona que no existe: {id}");
            let mut campos: Vec<&str> = c.as_object().unwrap().keys().map(String::as_str).collect();
            campos.sort();
            assert_eq!(campos, ["etiqueta", "hora", "motivo", "nivel"]);
        }
    }
}

#[laravel::test]
async fn planeacion_recibe_lon_lat_de_cada_vivienda(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    let datos = app.get("/api/panel").acting_as(&user).await.json();

    let inm = datos["inm"].as_array().unwrap();
    assert_eq!(inm.len(), 910);
    for i in inm {
        let (lon, lat) = (i["lon"].as_f64().unwrap(), i["lat"].as_f64().unwrap());
        assert!(en_la_ciudad(lon, lat), "{}: {lon}, {lat}", i["id"]);
        assert_eq!(lon, (lon * 1e6).round() / 1e6);
    }
    assert_eq!(datos["clima"].as_object().map(Map::len), Some(4));

    Ok(())
}

#[laravel::test]
async fn calidad_publica_el_total_del_jefe_mayor_sin_ids_ni_60_mas(app: Application) -> laravel::Result<()> {
    let user = User::factory().con_rol(Rol::Planeacion).create().await?;

    let response = app.get("/api/panel").acting_as(&user).await;
    response.assert_ok();
    let datos = response.json();

    let regla = datos["cal"]["reglas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["regla"] == "jefe_mayor_sin_adultos_mayores")
        .expect("falta la regla jefe_mayor_sin_adultos_mayores");
    assert_eq!(regla["conteo"], 148);
    assert_eq!(regla["ids"].as_array().map(Vec::len), Some(0));
    assert!(!datos.to_string().contains("60+"), "el panel publica «60+»");

    Ok(())
}

fn en_la_ciudad(lon: f64, lat: f64) -> bool {
    (-75.0..=-74.6).contains(&lon) && (10.8..=11.2).contains(&lat)
}

#[laravel::test]
async fn cada_rol_recibe_el_puntaje_medio_de_cada_zona(app: Application) -> laravel::Result<()> {
    let planeacion = User::factory().con_rol(Rol::Planeacion).create().await?;
    let completo = app.get("/api/panel").acting_as(&planeacion).await.json();

    for ver in ["planeacion", "campo", "publico"] {
        let datos = app
            .get(format!("/api/panel?ver={ver}"))
            .acting_as(&planeacion)
            .await
            .json();
        let zonas = datos["zonas"].as_object().unwrap();
        assert!(!zonas.is_empty());
        for (id, zona) in zonas {
            let mp = zona["mp"].as_f64().unwrap_or_else(|| panic!("{ver} {id} sin mp"));
            assert!((0.0..=100.0).contains(&mp), "{ver} {id}: {mp}");
            assert_eq!(mp, (mp * 10.0).round() / 10.0, "{ver} {id}: más de 1 decimal");
            let puntajes: Vec<f64> = completo["inm"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|i| i["z"] == id.as_str())
                .map(|i| i["p"].as_f64().unwrap())
                .collect();
            let media = puntajes.iter().sum::<f64>() / puntajes.len() as f64;
            assert!((mp - media).abs() <= 0.05 + 1e-9, "{ver} {id}: {mp} vs {media}");
        }
    }

    Ok(())
}

#[test]
fn el_publico_no_recibe_el_puntaje_medio_de_una_zona_con_pocas_viviendas() {
    let panel = Panel::desde(json!({
        "zonas": {
            "ZI-01": { "nom": "Uno", "inm": 50, "mp": 61.3 },
            "ZI-02": { "nom": "Dos", "inm": 3, "mp": 88.0 },
        },
    }));

    let publico = panel.vista(Rol::Publico);
    assert_eq!(publico["zonas"]["ZI-01"]["mp"], 61.3);
    assert!(publico["zonas"]["ZI-02"]["mp"].is_null());
    assert_eq!(panel.vista(Rol::Planeacion)["zonas"]["ZI-02"]["mp"], 88.0);
}

fn viviendas(zona: &str, nivel: &str, n: usize, personas: u64) -> Vec<Value> {
    (0..n)
        .map(|_| json!({ "z": zona, "n": nivel, "pe": personas, "m5": 1, "ma": 0, "di": 0, "p": 50.0, "pp": 5.0 }))
        .collect()
}

fn panel_de_conteos() -> Panel {
    let inm: Vec<Value> = [
        viviendas("ZI-01", "critico", 3, 2),
        viviendas("ZI-01", "alto", 20, 3),
        viviendas("ZI-01", "medio", 10, 3),
        viviendas("ZI-01", "bajo", 7, 3),
        viviendas("ZI-02", "alto", 2, 3),
        viviendas("ZI-02", "medio", 30, 3),
        viviendas("ZI-03", "critico", 6, 1),
        viviendas("ZI-03", "alto", 6, 1),
        viviendas("ZI-03", "bajo", 8, 1),
    ]
    .concat();
    let plan = |z: &str, orden: u64, mez: Value| json!({ "z": z, "med": "obra", "obra": { "nombre": "Canalización de cauce", "costo": 900.0 }, "costo": 950.0, "creub": 4000.0, "orden": orden, "mez": mez });
    Panel::desde(json!({
        "zonas": {
            "ZI-01": { "nom": "Uno", "inm": 40, "pca": 58, "coro": "x" },
            "ZI-02": { "nom": "Dos", "inm": 32, "pca": 6, "coro": "x" },
            "ZI-03": { "nom": "Tres", "inm": 20, "pca": 60, "coro": "x" },
        },
        "barrios": [
            { "b": "A", "n": 40, "pca": 58, "z": ["ZI-01"], "loc": null },
            { "b": "C", "n": 20, "pca": 60, "z": ["ZI-03"], "loc": null },
        ],
        "pca": [6.0, 60.0],
        "inm": inm,
        "plan": [
            plan("ZI-01", 2, json!({ "reubicar": 3, "obra": 30, "mejoramiento": 0, "vigilar": 0, "comunicar": 7 })),
            plan("ZI-02", 3, json!({ "reubicar": 0, "obra": 32, "mejoramiento": 0, "vigilar": 0, "comunicar": 0 })),
            plan("ZI-03", 1, json!({ "reubicar": 0, "obra": 12, "mejoramiento": 0, "vigilar": 0, "comunicar": 8 })),
        ],
    }))
}

#[test]
fn el_publico_recibe_conteos_por_nivel_y_se_suprimen_los_de_1_a_4() {
    let publico = panel_de_conteos().vista(Rol::Publico);
    let z = &publico["zonas"];

    // 3 críticos se ocultan y, con el total público, también el menor publicado (bajo, 7).
    assert_eq!(
        z["ZI-01"]["niv"],
        json!({ "critico": null, "alto": 20, "medio": 10, "bajo": null })
    );
    assert_eq!(
        z["ZI-01"]["pniv"],
        json!({ "critico": null, "alto": 60, "medio": 30, "bajo": null })
    );
    assert_eq!(z["ZI-01"]["pt"], 117);
    assert_eq!(z["ZI-01"]["vc"], json!({ "m5": null, "ma": null, "di": null }));
    assert_eq!(
        z["ZI-03"]["niv"],
        json!({ "critico": 6, "alto": 6, "medio": 0, "bajo": 8 })
    );
    assert_eq!(z["ZI-03"]["vc"], json!({ "m5": 6, "ma": 0, "di": 0 }));
    // 2 viviendas en alto o crítico: no se publica ningún conteo por nivel.
    assert_eq!(
        z["ZI-02"]["niv"],
        json!({ "critico": null, "alto": null, "medio": null, "bajo": null })
    );
}

#[test]
fn el_pca_no_deja_deducir_un_conteo_oculto() {
    let panel = panel_de_conteos();
    let publico = panel.vista(Rol::Publico);
    let z = &publico["zonas"];

    // Con crítico y bajo ocultos, el % y alto darían los críticos.
    assert!(z["ZI-01"]["pca"].is_null());
    // 2 viviendas en alto o crítico serían un conteo de 1 a 4.
    assert!(z["ZI-02"]["pca"].is_null());
    assert_eq!(z["ZI-03"]["pca"], 60);
    assert_eq!(publico["pca"], json!([60.0, 60.0]));
    assert_eq!(z["ZI-01"]["coro"], "rgba(89,97,108,0.12)");
    assert_eq!(publico["barrios"][0]["pca"], Value::Null);
    assert_eq!(publico["barrios"][1]["pca"], 60);
    assert_eq!(panel.vista(Rol::Planeacion)["zonas"]["ZI-01"]["pca"], 58);
}

#[test]
fn el_publico_recibe_el_plan_de_cada_zona_sin_costos() {
    let publico = panel_de_conteos().vista(Rol::Publico);
    let plan = &publico["zonas"]["ZI-01"]["plan"];

    assert_eq!(
        *plan,
        json!({
            "ord": 2, "med": "obra", "obra": "Canalización de cauce", "np": "bajo",
            "mez": { "reubicar": null, "obra": 30, "mejoramiento": 0, "vigilar": 0, "comunicar": null },
        })
    );
    assert_eq!(publico["zonas"]["ZI-03"]["plan"]["ord"], 1);
    assert!(!publico.to_string().contains("costo") && !publico.to_string().contains("creub"));
}

#[laravel::test]
async fn en_los_datos_reales_los_conteos_publicos_son_0_o_al_menos_5(app: Application) {
    let datos = app.get("/api/panel?ver=publico").await.json();

    let mut con_plan = 0;
    for (id, zona) in datos["zonas"].as_object().unwrap() {
        let mut conteos: Vec<&Value> = Vec::new();
        for grupo in ["niv", "pniv", "vc"] {
            conteos.extend(
                zona[grupo]
                    .as_object()
                    .unwrap_or_else(|| panic!("{id} sin {grupo}"))
                    .values(),
            );
        }
        conteos.push(&zona["pt"]);
        conteos.extend(zona["plan"]["mez"].as_object().unwrap().values());
        for c in conteos {
            assert!(
                c.is_null() || c.as_u64().is_some_and(|n| n == 0 || n >= 5),
                "{id}: conteo {c} expuesto"
            );
        }
        let niv = &zona["niv"];
        let par = |a: &str, b: &str| !niv[a].is_null() && !niv[b].is_null();
        if !zona["pca"].is_null() {
            assert!(
                par("critico", "alto") || par("medio", "bajo"),
                "{id}: el pca deja deducir un nivel"
            );
        }
        con_plan += usize::from(zona["plan"]["ord"].is_u64());
    }
    assert_eq!(con_plan, datos["zonas"].as_object().unwrap().len());
}

#[test]
fn las_personas_de_un_nivel_oculto_no_se_publican_ni_se_deducen_del_total() {
    let inm: Vec<Value> = [
        viviendas("ZI-01", "critico", 1, 6),
        viviendas("ZI-01", "alto", 20, 3),
        viviendas("ZI-01", "medio", 10, 3),
        viviendas("ZI-01", "bajo", 9, 3),
    ]
    .concat();
    let publico = Panel::desde(json!({
        "zonas": { "ZI-01": { "nom": "Uno", "inm": 40, "pca": 52 } },
        "inm": inm,
    }))
    .vista(Rol::Publico);
    let z = &publico["zonas"]["ZI-01"];

    assert!(z["niv"]["critico"].is_null());
    assert!(z["pniv"]["critico"].is_null(), "{}", z["pniv"]);
    assert_eq!(z["vc"], json!({ "m5": null, "ma": null, "di": null }));
    let ocultos = z["pniv"].as_object().unwrap().values().filter(|v| v.is_null()).count();
    assert!(z["pt"].is_null() || ocultos >= 2, "{} {}", z["pt"], z["pniv"]);
}

#[test]
fn con_una_vivienda_sin_nivel_el_publico_no_recibe_ningun_pca() {
    let mut inm = viviendas("ZI-01", "critico", 20, 2);
    inm.extend(viviendas("ZI-01", "bajo", 20, 2));
    inm.extend(viviendas("ZI-02", "alto", 10, 2));
    inm.push(json!({ "z": "ZI-02", "pe": 1 }));
    let publico = Panel::desde(json!({
        "zonas": {
            "ZI-01": { "nom": "Uno", "inm": 40, "pca": 50, "coro": "x" },
            "ZI-02": { "nom": "Dos", "inm": 11, "pca": 90, "coro": "x" },
        },
        "barrios": [{ "b": "A", "n": 40, "pca": 50, "z": ["ZI-01"], "loc": null }],
        "pca": [50.0, 90.0],
        "inm": inm,
    }))
    .vista(Rol::Publico);

    for id in ["ZI-01", "ZI-02"] {
        let z = &publico["zonas"][id];
        assert!(z["pca"].is_null(), "{id}");
        assert_eq!(z["coro"], "rgba(89,97,108,0.12)", "{id}");
        assert!(z.get("niv").is_none() && z.get("pniv").is_none(), "{id}");
    }
    assert_eq!(publico["pca"], json!([0, 0]));
    assert!(publico["barrios"][0]["pca"].is_null());
}

#[test]
fn si_el_inm_publico_no_cuadra_con_las_viviendas_no_se_publican_conteos() {
    let inm: Vec<Value> = [viviendas("ZI-01", "critico", 10, 2), viviendas("ZI-01", "bajo", 10, 2)].concat();
    let publico = Panel::desde(json!({
        "zonas": { "ZI-01": { "nom": "Uno", "inm": 23, "pca": 50 } },
        "inm": inm,
    }))
    .vista(Rol::Publico);
    let z = &publico["zonas"]["ZI-01"];

    let nulos = json!({ "critico": null, "alto": null, "medio": null, "bajo": null });
    assert_eq!(z["niv"], nulos);
    assert_eq!(z["pniv"], nulos);
    assert_eq!(z["vc"], json!({ "m5": null, "ma": null, "di": null }));
    assert!(z["pca"].is_null());
}

#[test]
fn las_viviendas_sin_puntaje_no_cuentan_en_el_nivel_despues_del_plan() {
    let plan = json!({ "z": "ZI-01", "med": "obra", "orden": 1, "mez": { "obra": 10 } });
    let mut con = viviendas("ZI-01", "critico", 5, 2);
    for i in &mut con {
        i["pp"] = json!(90.0);
    }
    let mut sin = viviendas("ZI-01", "critico", 5, 2);
    for i in &mut sin {
        i.as_object_mut().unwrap().retain(|k, _| k != "p" && k != "pp");
    }
    let panel = |inm: Vec<Value>| {
        Panel::desde(json!({ "zonas": { "ZI-01": { "nom": "Uno", "inm": 10 } }, "inm": inm, "plan": [plan.clone()] }))
            .vista(Rol::Publico)
    };

    assert_eq!(
        panel([con, sin.clone()].concat())["zonas"]["ZI-01"]["plan"]["np"],
        "critico"
    );
    assert!(panel([sin.clone(), sin].concat())["zonas"]["ZI-01"]["plan"]["np"].is_null());
}

#[laravel::test]
async fn el_boletin_publico_va_dentro_de_la_zona_y_solo_con_agregados(app: Application) -> laravel::Result<()> {
    use std::time::Instant;

    use app::models::{Boletin, Criterio, Decision, EstadoBoletin, EstadoIntervencion, Intervencion};
    use app::services::boletines::{self, Zona};
    use laravel::db::Json as JsonColumna;
    use laravel::model::create;

    let actual = laravel::resolve::<Panel>().await?.actual();
    let zona_id = actual.motor().unwrap().plan.zonas[0].zona.clone();
    let decision = create!(Decision {
        version: actual.v, criterio: Criterio::Criticos, monto: 1, gasto: 1, criticos_antes: 0, criticos_despues: 0,
        personas: 0, menores_5: 0, adultos_mayores: 0, discapacidad: 0, nota: Some("Nota interna".to_owned()), user_id: None::<u64>,
    })
    .await?;
    let intervencion = create!(Intervencion {
        decision_id: decision.id, zona: zona_id.clone(), medida: "obra".to_owned(), costo: 987_654, estado: EstadoIntervencion::Aprobada,
    })
    .await?;
    let zona = Zona::de(actual.motor().unwrap(), &intervencion);
    let redaccion = boletines::con_plantilla(&zona, boletines::SIN_SERVIDOR, Instant::now());
    create!(Boletin {
        version: actual.v, decision_id: decision.id, zona: zona_id.clone(), estado: EstadoBoletin::Publicado,
        contenido: JsonColumna(boletines::contenido(&zona, &redaccion)), modelo: None::<String>, origen: None::<String>, ms: 0,
        creado_por: None::<u64>, publicado_por: None::<u64>, publicado_en: Some(laravel::now()),
    })
    .await?;

    let response = app.get("/api/panel").await;
    response.assert_ok();
    let datos = response.json();
    assert_solo_agregados(&datos);
    let boletin = &datos["zonas"][zona_id.as_str()]["boletin"];
    assert_eq!(
        claves(boletin),
        ["acciones", "con_ia", "cuando_llamar", "publicado_en", "que_haremos", "resumen", "titulo"]
    );
    assert_eq!(boletin["con_ia"], false);
    let texto = boletin.to_string();
    for prohibido in ["987654", "987.654", "Nota interna", "sms", "\"id\"", "modelo", "publicado_por"] {
        assert!(!texto.contains(prohibido), "el boletín público contiene {prohibido}");
    }
    Ok(())
}

#[laravel::test]
async fn la_explicacion_de_mi_vivienda_solo_trae_texto_y_acciones(app: Application) -> laravel::Result<()> {
    use app::models::{EstadoExplicacion, Explicacion};
    use app::services::explicaciones;
    use laravel::db::Json as JsonColumna;
    use laravel::model::create;

    let planeacion = User::factory().con_rol(Rol::Planeacion).create().await?;
    let datos = app.get("/api/panel").acting_as(&planeacion).await.json();
    let i = datos["inm"].as_array().unwrap().iter().find(|i| i["dir"].as_str().is_some_and(|d| !d.is_empty())).unwrap().clone();
    let actual = laravel::resolve::<Panel>().await?.actual();
    let c = explicaciones::de_vivienda(actual.motor().unwrap(), i["z"].as_str().unwrap(), i["n"].as_str().unwrap(), i["me"].as_str().unwrap()).unwrap();
    let r = explicaciones::con_plantilla(&c, explicaciones::SIN_SERVIDOR, std::time::Instant::now());
    create!(Explicacion {
        version: actual.v, clave: c.clave(), estado: EstadoExplicacion::Aprobada, contenido: JsonColumna(explicaciones::contenido(&c, &r)),
        modelo: Some("modelo-x".to_owned()), origen: None::<String>, ms: 0, aprobada_por: Some(planeacion.id), aprobada_en: Some(laravel::now()),
    })
    .await?;

    let respuesta = app.post("/api/vivienda").json(json!({ "acepta": true, "direccion": i["dir"], "clave": i["cl"] })).await.json();
    let e = &respuesta["explicacion"];
    assert_eq!(claves(e), ["acciones", "con_ia", "por_que", "resumen"]);
    for a in e["acciones"].as_array().unwrap() {
        assert_eq!(claves(a), ["fuente", "texto", "url"]);
    }
    let texto = e.to_string();
    for prohibido in ["modelo-x", "clave", "\"id\"", "aprobada", c.clave().as_str()] {
        assert!(!texto.contains(prohibido), "la explicación pública contiene {prohibido}");
    }

    let zona = app.post("/api/vivienda").json(json!({ "acepta": true, "zona": i["z"] })).await.json();
    assert_eq!(zona["estado"], "zona");
    assert!(zona.get("explicacion").is_none(), "sin vivienda no hay explicación");
    Ok(())
}
