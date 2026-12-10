use app::config::panel::PanelConfig;
use app::models::{Rol, User};
use app::services::panel::{Panel, llave_claves, normalizar_direccion};
use laravel::testing::prelude::*;
use serde_json::Value;

const ALFABETO: &str = "23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
const PERSONALES: [&str; 12] = [
    "\"pe\"",
    "\"m5\"",
    "\"ma\"",
    "\"di\"",
    "\"hog\"",
    "\"per\"",
    "\"acep\"",
    "HOG-",
    "telefono",
    "\"sexo",
    "edad_",
    "canal_contacto",
];

async fn inmuebles(app: &Application, rol: Rol) -> laravel::Result<Vec<Value>> {
    let user = User::factory().con_rol(rol).create().await?;
    let response = app.get("/api/panel").acting_as(&user).await;
    response.assert_ok();
    Ok(response.json()["inm"].as_array().unwrap().clone())
}

/// Una vivienda cuya dirección no comparte con otra.
fn unica(inm: &[Value]) -> &Value {
    inm.iter()
        .find(|i| inm.iter().filter(|j| j["dir"] == i["dir"]).count() == 1)
        .unwrap()
}

fn sin_datos_personales(respuesta: &Value) {
    let texto = respuesta.to_string();
    for prohibido in PERSONALES {
        assert!(!texto.contains(prohibido), "la respuesta contiene {prohibido}: {texto}");
    }
}

#[laravel::test]
async fn la_clave_es_estable_de_8_caracteres_y_unica(app: Application) -> laravel::Result<()> {
    let campo = inmuebles(&app, Rol::Campo).await?;
    let planeacion = inmuebles(&app, Rol::Planeacion).await?;

    let mut claves: Vec<&str> = campo.iter().map(|i| i["cl"].as_str().unwrap()).collect();
    for clave in &claves {
        assert_eq!(clave.len(), 8, "{clave}");
        assert!(clave.chars().all(|c| ALFABETO.contains(c)), "{clave}");
    }
    for (c, p) in campo.iter().zip(&planeacion) {
        assert_eq!(c["cl"], p["cl"]);
    }
    claves.sort_unstable();
    claves.dedup();
    assert_eq!(claves.len(), campo.len());

    let otra_vez = inmuebles(&app, Rol::Campo).await?;
    assert_eq!(campo[0]["cl"], otra_vez[0]["cl"]);

    Ok(())
}

#[laravel::test]
async fn el_publico_no_recibe_claves(app: Application) -> laravel::Result<()> {
    let sin_sesion = app.get("/api/panel").await.json().to_string();
    assert!(!sin_sesion.contains("\"cl\""));

    let user = User::factory().con_rol(Rol::Publico).create().await?;
    let con_sesion = app.get("/api/panel").acting_as(&user).await.json().to_string();
    assert!(!con_sesion.contains("\"cl\""));

    Ok(())
}

#[test]
fn la_direccion_se_normaliza() {
    let base = normalizar_direccion("Calle 52 # 28-26");
    for variante in [
        "CALLE 52 # 28-26",
        "  calle   52 #28 - 26 ",
        "Cl 52 No. 28-26",
        "Cll. 52 N° 28-26",
        "Cálle 52 nº 28 26",
    ] {
        assert_eq!(normalizar_direccion(variante), base, "{variante}");
    }
    assert_eq!(
        normalizar_direccion("Cra. 5 No. 3-2"),
        normalizar_direccion("Carrera 5 # 3-2")
    );
    assert_eq!(
        normalizar_direccion("KR 5 # 3-2"),
        normalizar_direccion("Carrera 5 # 3-2")
    );
    assert_ne!(
        normalizar_direccion("Calle 5 # 3-2"),
        normalizar_direccion("Carrera 5 # 3-2")
    );
}

#[laravel::test]
async fn con_la_clave_correcta_se_ve_la_vivienda(app: Application) -> laravel::Result<()> {
    let inm = inmuebles(&app, Rol::Planeacion).await?;
    let i = unica(&inm);

    let response = app
        .post("/api/vivienda")
        .json(json!({ "acepta": true, "direccion": i["dir"], "clave": i["cl"].as_str().unwrap().to_lowercase() }))
        .await;

    response.assert_ok();
    let r = response.json();
    assert_eq!(r["estado"], "vivienda");
    assert_eq!(r["vivienda"]["id"], i["id"]);
    assert_eq!(r["vivienda"]["n"], i["n"]);
    assert_eq!(r["vivienda"]["p"], i["p"]);
    assert_eq!(r["vivienda"]["me"], i["me"]);
    assert!(r["vivienda"]["medida"].as_str().is_some_and(|m| !m.is_empty()));
    assert_eq!(r["zona"], zona_publica(&app, i["z"].as_str().unwrap()).await);
    assert!(r["que_hacer"]["antes"].as_array().is_some_and(|a| !a.is_empty()));
    assert!(r.get("message").is_none());
    assert!(r["vivienda"].get("cl").is_none());
    sin_datos_personales(&r);

    Ok(())
}

#[laravel::test]
async fn la_direccion_es_obligatoria(app: Application) {
    app.post("/api/vivienda")
        .json(json!({ "acepta": true, "clave": "ABCDEFGH" }))
        .await
        .assert_unprocessable();
}

async fn zona_publica(app: &Application, id: &str) -> Value {
    let z = &app.get("/api/panel").await.json()["zonas"][id];
    json!({ "id": id, "nom": z["nom"], "tipo": z["tipo"], "loc": z["loc"], "pca": z["pca"], "umbral": z["umbral"] })
}

/// Otra dirección de la misma calle que no está en el registro.
fn vecina(inm: &[Value], dir: &str) -> String {
    let calle = dir.split('#').next().unwrap().trim();
    let otra = format!("{calle} # 999-99");
    assert!(inm.iter().all(|i| i["dir"] != otra.as_str()));
    otra
}

async fn consultar(app: &Application, mut cuerpo: Value) -> String {
    cuerpo["acepta"] = json!(true);
    let response = app.post("/api/vivienda").json(cuerpo).await;
    response.assert_ok();
    response.text()
}

#[laravel::test]
async fn sin_clave_la_respuesta_no_revela_si_la_direccion_esta_en_el_registro(app: Application) -> laravel::Result<()> {
    let inm = inmuebles(&app, Rol::Campo).await?;
    let i = unica(&inm);
    let dir = i["dir"].as_str().unwrap();
    let otra = vecina(&inm, dir);

    let registrada = consultar(&app, json!({ "direccion": dir })).await;
    assert_eq!(registrada, consultar(&app, json!({ "direccion": otra })).await);

    let r: Value = serde_json::from_str(&registrada).unwrap();
    assert_eq!(r["estado"], "elige_zona");
    assert_eq!(
        r["message"],
        "Para ver tu zona, elige tu barrio o tu zona abajo. Para ver tu casa, usa la clave de la visita."
    );
    let publicas = app.get("/api/panel").await.json()["zonas"].as_object().unwrap().len();
    assert_eq!(r["zonas"].as_array().unwrap().len(), publicas);
    assert!(r["zonas"][0]["id"].is_string() && r["zonas"][0]["nom"].is_string());
    assert!(r.get("vivienda").is_none() && !registrada.contains("INM-"));
    sin_datos_personales(&r);

    let errada = consultar(&app, json!({ "direccion": dir, "clave": "ZZZZZZZZ" })).await;
    assert_eq!(
        errada,
        consultar(&app, json!({ "direccion": otra, "clave": "ZZZZZZZZ" })).await
    );
    let e: Value = serde_json::from_str(&errada).unwrap();
    assert_eq!(e["estado"], "elige_zona");
    assert_eq!(
        e["message"],
        "La clave no coincide con esa dirección. Revisa la clave o elige tu zona."
    );

    Ok(())
}

#[laravel::test]
async fn un_prefijo_de_la_direccion_no_permite_enumerar_el_registro(app: Application) {
    let prefijo = consultar(&app, json!({ "direccion": "Calle 60" })).await;
    let inexistente = consultar(&app, json!({ "direccion": "Carrera 999 # 1-1" })).await;

    assert_eq!(prefijo, inexistente);
    assert!(!prefijo.contains("ambigua") && !prefijo.contains("no_encontrada"));
}

#[laravel::test]
async fn al_elegir_la_zona_se_ve_la_de_la_vista_publica(app: Application) -> laravel::Result<()> {
    let inm = inmuebles(&app, Rol::Campo).await?;
    let i = unica(&inm);
    let zona = i["z"].as_str().unwrap();
    let publica = zona_publica(&app, zona).await;

    let r: Value =
        serde_json::from_str(&consultar(&app, json!({ "direccion": i["dir"], "zona": zona })).await).unwrap();
    assert_eq!(r["estado"], "zona");
    assert_eq!(r["zona"], publica);
    assert!(r.get("message").is_none() && r.get("vivienda").is_none());
    assert!(r["que_hacer"]["antes"].as_array().is_some_and(|a| !a.is_empty()));
    sin_datos_personales(&r);

    let otra = vecina(&inm, i["dir"].as_str().unwrap());
    let errada = consultar(
        &app,
        json!({ "direccion": i["dir"], "clave": "ZZZZZZZZ", "zona": zona }),
    )
    .await;
    assert_eq!(
        errada,
        consultar(&app, json!({ "direccion": otra, "clave": "ZZZZZZZZ", "zona": zona })).await
    );
    let e: Value = serde_json::from_str(&errada).unwrap();
    assert_eq!(e["estado"], "zona");
    assert_eq!(e["message"], "La clave no coincide.");
    assert_eq!(e["zona"], publica);

    Ok(())
}

#[laravel::test]
async fn una_zona_desconocida_vuelve_a_pedir_la_zona(app: Application) {
    let r: Value =
        serde_json::from_str(&consultar(&app, json!({ "direccion": "Calle 60 # 28-12", "zona": "ZZ-99" })).await)
            .unwrap();

    assert_eq!(r["estado"], "elige_zona");
}

#[laravel::test]
async fn una_direccion_en_dos_zonas_con_la_clave_da_esa_vivienda(app: Application) -> laravel::Result<()> {
    let inm = inmuebles(&app, Rol::Planeacion).await?;
    let (i, j) = inm
        .iter()
        .find_map(|i| Some((i, inm.iter().find(|j| j["dir"] == i["dir"] && j["z"] != i["z"])?)))
        .expect("el sample tiene una dirección repetida en dos zonas");

    for casa in [i, j] {
        let r = app
            .post("/api/vivienda")
            .json(json!({ "acepta": true, "direccion": casa["dir"], "clave": casa["cl"] }))
            .await
            .json();
        assert_eq!(r["estado"], "vivienda", "{r}");
        assert_eq!(r["vivienda"]["id"], casa["id"]);
    }

    Ok(())
}

#[laravel::test]
async fn una_clave_larga_se_reporta_en_la_clave_y_no_en_la_direccion(app: Application) {
    let response = app
        .post("/api/vivienda")
        .json(json!({ "acepta": true, "direccion": "Calle 60 # 28-12", "clave": "A".repeat(21) }))
        .await;

    response.assert_unprocessable();
    response.assert_invalid(&["clave"]).assert_valid(&["direccion"]);
    assert_eq!(response.json()["message"], "La clave de la visita tiene 8 caracteres.");
}

#[laravel::test]
async fn sin_direccion_se_pide_la_direccion(app: Application) {
    let response = app
        .post("/api/vivienda")
        .json(json!({ "acepta": true, "clave": "ABCDEFGH" }))
        .await;

    response.assert_invalid(&["direccion"]);
    assert_eq!(response.json()["message"], "Escribe la dirección de tu vivienda.");
}

#[test]
fn la_n_de_norte_no_se_descarta() {
    assert_eq!(normalizar_direccion("Calle 5 N # 3-2"), "calle 5 norte 3 2");
    assert_eq!(
        normalizar_direccion("Calle 5 N # 3-2"),
        normalizar_direccion("Calle 5 Norte # 3-2")
    );
    assert_ne!(
        normalizar_direccion("Calle 5 N # 3-2"),
        normalizar_direccion("Calle 5 # 3-2")
    );
    assert_eq!(
        normalizar_direccion("Calle 5 N° 3-2"),
        normalizar_direccion("Calle 5 # 3-2")
    );
    assert_eq!(
        normalizar_direccion("Calle 5 Nro. 3-2"),
        normalizar_direccion("Calle 5 # 3-2")
    );
}

/// El constructor de la app escribe «Calle 60A # 28B-12» y «Avenida Calle»; el registro puede
/// traer la letra separada o la abreviatura.
#[test]
fn la_direccion_del_constructor_coincide_con_sus_variantes() {
    assert_eq!(
        normalizar_direccion("Calle 60A # 28B-12"),
        normalizar_direccion("Cl 60 A No. 28 B 12")
    );
    assert_eq!(
        normalizar_direccion("Avenida Calle 80 # 20-5"),
        normalizar_direccion("AC 80 # 20-5")
    );
    assert_eq!(
        normalizar_direccion("Transversal 4 Bis # 2-1"),
        normalizar_direccion("Tv 4bis # 2-1")
    );
    assert_eq!(
        normalizar_direccion("Kilómetro 5 # 2-1"),
        normalizar_direccion("km 5 # 2-1")
    );
}

// Barrio (S9): lleva a su zona con los datos públicos; sin clave la respuesta no depende de la dirección.

async fn barrios_publicos(app: &Application) -> Vec<Value> {
    app.get("/api/panel").await.json()["barrios"]
        .as_array()
        .unwrap()
        .clone()
}

fn zonas_del(barrio: &Value) -> Vec<&str> {
    barrio["z"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect()
}

#[laravel::test]
async fn sin_clave_con_el_barrio_la_respuesta_no_depende_de_la_direccion(app: Application) -> laravel::Result<()> {
    let inm = inmuebles(&app, Rol::Campo).await?;
    let i = unica(&inm);
    let dir = i["dir"].as_str().unwrap();
    let barrio = i["b"].as_str().unwrap();
    let otra = vecina(&inm, dir);

    let registrada = consultar(&app, json!({ "direccion": dir, "barrio": barrio })).await;
    assert_eq!(
        registrada,
        consultar(&app, json!({ "direccion": otra, "barrio": barrio })).await
    );
    assert_eq!(registrada, consultar(&app, json!({ "barrio": barrio })).await);
    assert!(!registrada.contains("INM-"));

    let errada = consultar(&app, json!({ "direccion": dir, "clave": ERRADA, "barrio": barrio })).await;
    assert_eq!(
        errada,
        consultar(&app, json!({ "direccion": otra, "clave": ERRADA, "barrio": barrio })).await
    );
    sin_datos_personales(&serde_json::from_str(&errada).unwrap());

    Ok(())
}

#[laravel::test]
async fn el_barrio_de_una_zona_lleva_a_esa_zona_publica(app: Application) {
    let barrios = barrios_publicos(&app).await;
    let b = barrios.iter().find(|b| zonas_del(b).len() == 1).unwrap();
    let zona = zonas_del(b)[0];

    let r: Value = serde_json::from_str(&consultar(&app, json!({ "barrio": b["b"] })).await).unwrap();
    assert_eq!(r["estado"], "zona");
    assert_eq!(r["zona"], zona_publica(&app, zona).await);
    assert!(r.get("message").is_none());

    let mayusculas = b["b"].as_str().unwrap().to_uppercase();
    let r2: Value = serde_json::from_str(&consultar(&app, json!({ "barrio": mayusculas })).await).unwrap();
    assert_eq!(r2["zona"]["id"], zona);
}

#[laravel::test]
async fn el_barrio_de_varias_zonas_ofrece_solo_esas_zonas(app: Application) {
    let barrios = barrios_publicos(&app).await;
    let b = barrios
        .iter()
        .find(|b| zonas_del(b).len() > 1)
        .expect("el sample tiene un barrio en dos zonas");
    let publicas = app.get("/api/panel").await.json()["zonas"].clone();

    let r: Value = serde_json::from_str(&consultar(&app, json!({ "barrio": b["b"] })).await).unwrap();
    assert_eq!(r["estado"], "elige_zona");
    assert_eq!(r["message"], "Tu barrio está en varias zonas. Elige la tuya.");
    let mut ids: Vec<&str> = r["zonas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|z| z["id"].as_str().unwrap())
        .collect();
    ids.sort_unstable();
    let mut esperadas = zonas_del(b);
    esperadas.sort_unstable();
    assert_eq!(ids, esperadas);
    for z in r["zonas"].as_array().unwrap() {
        let p = &publicas[z["id"].as_str().unwrap()];
        assert_eq!(
            z,
            &json!({ "id": z["id"], "nom": p["nom"], "tipo": p["tipo"], "pca": p["pca"] })
        );
    }

    let elegida = ids[1];
    let z: Value = serde_json::from_str(&consultar(&app, json!({ "barrio": b["b"], "zona": elegida })).await).unwrap();
    assert_eq!(z["estado"], "zona");
    assert_eq!(z["zona"]["id"], elegida);
}

#[laravel::test]
async fn un_barrio_que_no_esta_en_la_lista_publica_se_rechaza(app: Application) {
    let response = app
        .post("/api/vivienda")
        .json(json!({ "acepta": true, "barrio": "Barrio Inventado" }))
        .await;

    response.assert_unprocessable();
    response.assert_invalid(&["barrio"]);
    assert_eq!(response.json()["message"], "Elige tu barrio de la lista.");
    app.assert_database_count("consentimientos", 0).await;
}

#[laravel::test]
async fn una_clave_errada_no_anota_la_aceptacion(app: Application) {
    app.post("/api/vivienda")
        .json(json!({ "acepta": true, "direccion": "Calle 1 # 2-3", "clave": "ZZZZZZZZ" }))
        .await
        .assert_ok();
    app.assert_database_count("consentimientos", 0).await;
}

// La pantalla manda null en los campos vacíos: solo barrio, sin dirección ni clave, debe mostrar la zona.
#[laravel::test]
async fn con_solo_el_barrio_y_campos_vacios_en_null_se_ve_la_zona(app: Application) {
    let barrios = barrios_publicos(&app).await;
    let b = barrios.iter().find(|b| zonas_del(b).len() == 1).unwrap();
    let cuerpo = json!({ "barrio": b["b"], "direccion": null, "clave": null, "zona": null });

    let r: Value = serde_json::from_str(&consultar(&app, cuerpo).await).unwrap();
    assert_eq!(r["estado"], "zona");
    assert_eq!(r["zona"]["id"], zonas_del(b)[0]);
}

#[laravel::test]
async fn sin_barrio_ni_direccion_se_ofrecen_todas_las_zonas(app: Application) {
    let r: Value = serde_json::from_str(&consultar(&app, json!({})).await).unwrap();
    let publicas = app.get("/api/panel").await.json()["zonas"].as_object().unwrap().len();

    assert_eq!(r["estado"], "elige_zona");
    assert_eq!(
        r["message"],
        "Para ver tu zona, elige tu barrio o tu zona abajo. Para ver tu casa, usa la clave de la visita."
    );
    assert_eq!(r["zonas"].as_array().unwrap().len(), publicas);
}

// Límite de intentos: 5 claves erradas por minuto; las consultas sin clave, 30 por minuto.

const ERRADA: &str = "ZZZZZZZZ";

async fn con_clave(app: &Application, ip: [u8; 4], cliente: Option<&str>) -> u16 {
    let mut request = app
        .post("/api/vivienda")
        .with_ip(ip)
        .json(json!({ "acepta": true, "direccion": "Calle 60 # 28-12", "clave": ERRADA }));
    if let Some(cliente) = cliente {
        request = request.header("x-forwarded-for", cliente);
    }
    request.await.status().as_u16()
}

#[laravel::test]
async fn mas_de_5_claves_erradas_por_minuto_responden_429(app: Application) {
    for _ in 0..5 {
        assert_eq!(con_clave(&app, [203, 0, 113, 9], None).await, 200);
    }

    let response = app
        .post("/api/vivienda")
        .with_ip([203, 0, 113, 9])
        .json(json!({ "acepta": true, "direccion": "Calle 60 # 28-12", "clave": ERRADA }))
        .await;
    response.assert_status(429);
    assert_eq!(
        response.json()["message"],
        "Demasiados intentos. Espera un minuto y vuelve a intentarlo."
    );

    app.travel(2.minutes());
    assert_eq!(con_clave(&app, [203, 0, 113, 9], None).await, 200);
}

#[laravel::test]
async fn las_consultas_sin_clave_no_gastan_los_intentos_de_clave(app: Application) {
    for _ in 0..10 {
        app.post("/api/vivienda")
            .with_ip([203, 0, 113, 10])
            .json(json!({ "acepta": true, "direccion": "Calle 60 # 28-12" }))
            .await
            .assert_ok();
    }

    assert_eq!(con_clave(&app, [203, 0, 113, 10], None).await, 200);
}

#[laravel::test]
async fn mas_de_30_consultas_por_minuto_responden_429(app: Application) {
    let consulta = || {
        app.post("/api/vivienda")
            .with_ip([203, 0, 113, 11])
            .json(json!({ "acepta": true, "direccion": "Calle 60 # 28-12" }))
    };
    // El límite devuelve un intento cada 2 s; la primera consulta carga el panel y puede tardar
    // más que eso, así que el reloj queda quieto para que las 31 caigan en el mismo minuto.
    app.freeze_time();
    for _ in 0..30 {
        consulta().await.assert_ok();
    }

    consulta().await.assert_status(429);
}

fn detras_del_proxy() -> Application {
    app::testing::configure()
        .with_env("TRUSTED_PROXIES", "10.0.0.0/8")
        .create()
}

#[laravel::test(app = detras_del_proxy)]
async fn detras_del_proxy_cada_cliente_tiene_su_limite(app: Application) {
    for _ in 0..5 {
        assert_eq!(con_clave(&app, [10, 0, 0, 2], Some("198.51.100.1")).await, 200);
    }
    assert_eq!(con_clave(&app, [10, 0, 0, 2], Some("198.51.100.1")).await, 429);

    assert_eq!(con_clave(&app, [10, 0, 0, 2], Some("198.51.100.2")).await, 200);
}

#[laravel::test(app = detras_del_proxy)]
async fn un_cliente_que_no_es_el_proxy_no_cambia_su_ip_con_el_encabezado(app: Application) {
    for k in 0..5 {
        assert_eq!(
            con_clave(&app, [203, 0, 113, 12], Some(&format!("198.51.100.{k}"))).await,
            200
        );
    }

    assert_eq!(con_clave(&app, [203, 0, 113, 12], Some("198.51.100.99")).await, 429);
}

// Clave de la visita estable: sale de CLAVE_VISITA_SECRETO, no de APP_KEY.

fn config() -> PanelConfig {
    PanelConfig {
        datos: None,
        clima: None,
        osm: None,
        cargas: None,
    }
}

fn claves(llave: &[u8]) -> Vec<Value> {
    let c = config();
    let panel = Panel::de_carpeta(&c, llave, 1, &c.ruta_datos()).unwrap();
    panel.vista(Rol::Planeacion)["inm"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| json!([i["id"], i["cl"]]))
        .collect()
}

#[laravel::test]
async fn la_clave_es_la_misma_con_el_mismo_secreto_y_cambia_con_otro(_app: Application) {
    let a = llave_claves(Some("secreto-a"), "app-key-1");
    assert_eq!(claves(&a), claves(&llave_claves(Some("secreto-a"), "app-key-2")));
    assert_ne!(claves(&a), claves(&llave_claves(Some("secreto-b"), "app-key-1")));

    assert_eq!(
        claves(&llave_claves(None, "app-key-1")),
        claves(&llave_claves(None, "app-key-1"))
    );
    assert_ne!(
        claves(&llave_claves(None, "app-key-1")),
        claves(&llave_claves(None, "app-key-2"))
    );
    assert_ne!(claves(&llave_claves(None, "secreto-a")), claves(&a));
}

fn con_secreto() -> Application {
    app::testing::configure()
        .with_env("CLAVE_VISITA_SECRETO", "secreto-de-prueba")
        .create()
}

#[laravel::test(app = con_secreto)]
async fn la_app_firma_las_claves_con_clave_visita_secreto(app: Application) -> laravel::Result<()> {
    let inm = inmuebles(&app, Rol::Planeacion).await?;
    let esperadas = claves(&llave_claves(Some("secreto-de-prueba"), "otra"));

    let recibidas: Vec<Value> = inm.iter().map(|i| json!([i["id"], i["cl"]])).collect();
    assert_eq!(recibidas, esperadas);

    Ok(())
}

/// Lo que escribe el constructor (lib/direccion.ts, `formatear`) y el texto que pegó la familia
/// se comparan igual en el servidor: el sentido y la letra de la placa quedan al final.
#[test]
fn la_direccion_del_constructor_conserva_el_sentido_y_la_letra_de_la_placa() {
    for (original, constructor) in [
        ("Carrera 72 # 48-15 Sur", "Carrera 72 # 48-15 Sur"),
        ("Cra 72 No. 48-15 sur", "Carrera 72 # 48-15 Sur"),
        ("Calle 60 # 28-12A", "Calle 60 # 28-12A"),
        ("cl 60 28 12 a", "Calle 60 # 28-12A"),
        ("Calle 5 # 3-2 N", "Calle 5 # 3-2 Norte"),
        ("Calle 5 # 3-2 Norte", "Calle 5 # 3-2 Norte"),
        ("Cra 28 No. 60-12", "Carrera 28 # 60-12"),
        ("cl 60 28 12", "Calle 60 # 28-12"),
        ("Calle 60A Bis Sur # 28B-12", "Calle 60A Bis Sur # 28B-12"),
        ("Calle 60 # 28-12 Este 2", "Calle 60 # 28-12 Este 2"),
    ] {
        assert_eq!(
            normalizar_direccion(constructor),
            normalizar_direccion(original),
            "{original}"
        );
    }
    assert_ne!(
        normalizar_direccion("Carrera 72 # 48-15 Sur"),
        normalizar_direccion("Carrera 72 Sur # 48-15")
    );
    assert_ne!(
        normalizar_direccion("Calle 60 # 28-12A"),
        normalizar_direccion("Calle 60 # 28-12")
    );
}

// Barrio + dirección + clave: la clave decide la vivienda, no la zona del barrio.

const CLAVE_CASA: &str = "ABCD2345";

fn panel_barrio_y_clave() -> Panel {
    Panel::desde(json!({
        "zonas": {
            "ZT-01": { "nom": "Cañada", "tipo": "inundacion", "loc": "Norte", "pca": 10 },
            "ZT-02": { "nom": "Ladera", "tipo": "deslizamiento", "loc": "Norte", "pca": 20 },
        },
        "barrios": [
            { "b": "Centro", "z": ["ZT-01"], "n": 10 },
            { "b": "Vacío", "z": ["ZX-99"], "n": 10 },
        ],
        "inm": [
            { "id": "INM-1", "dir": "Calle 60 # 28-12A", "cl": CLAVE_CASA, "z": "ZT-02", "b": "Centro",
              "n": "critico", "p": 80, "me": "reubicar", "mo": "Ladera" },
            { "id": "INM-2", "dir": "Carrera 72 # 48-15 Sur", "cl": "WXYZ6789", "z": "ZT-01", "b": "Centro",
              "n": "bajo", "p": 10, "me": "comunicar", "mo": "Cañada" },
        ],
    }))
}

#[laravel::test]
async fn con_barrio_direccion_y_clave_se_ve_la_casa_de_su_zona(app: Application) {
    app.swap(panel_barrio_y_clave());

    let r: Value = serde_json::from_str(
        &consultar(
            &app,
            json!({ "barrio": "centro", "direccion": "cl 60 28 12 a", "clave": CLAVE_CASA }),
        )
        .await,
    )
    .unwrap();
    assert_eq!(r["estado"], "vivienda");
    assert_eq!(r["vivienda"]["id"], "INM-1");
    assert_eq!(r["zona"]["id"], "ZT-02");

    let con_zona: Value = serde_json::from_str(
        &consultar(
            &app,
            json!({ "barrio": "Centro", "direccion": "Calle 60 # 28-12A", "clave": CLAVE_CASA, "zona": "ZT-01" }),
        )
        .await,
    )
    .unwrap();
    assert_eq!(con_zona["vivienda"]["id"], "INM-1");
    assert_eq!(con_zona["zona"]["id"], "ZT-02");
}

#[laravel::test]
async fn una_clave_correcta_con_la_direccion_de_otra_casa_no_revela_nada(app: Application) {
    app.swap(panel_barrio_y_clave());

    let otra = consultar(
        &app,
        json!({ "barrio": "Centro", "direccion": "Carrera 72 # 48-15 Sur", "clave": CLAVE_CASA }),
    )
    .await;
    let inventada = consultar(
        &app,
        json!({ "barrio": "Centro", "direccion": "Carrera 72 # 999-99", "clave": CLAVE_CASA }),
    )
    .await;
    assert_eq!(otra, inventada);
    assert!(!otra.contains("INM-"), "{otra}");
    let r: Value = serde_json::from_str(&otra).unwrap();
    assert_eq!(r["estado"], "zona");
    assert_eq!(r["zona"]["id"], "ZT-01");
    assert_eq!(r["message"], "La clave no coincide.");
}

#[laravel::test]
async fn un_barrio_sin_zonas_publicas_ofrece_todas_las_zonas(app: Application) {
    app.swap(panel_barrio_y_clave());

    let r: Value = serde_json::from_str(&consultar(&app, json!({ "barrio": "Vacío" })).await).unwrap();
    assert_eq!(r["estado"], "elige_zona");
    assert_eq!(r["message"], "Elige la zona donde está tu vivienda.");
    let mut ids: Vec<&str> = r["zonas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|z| z["id"].as_str().unwrap())
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, ["ZT-01", "ZT-02"]);
}

// ------------------------------------------------------------------ explicación aprobada (ia-biblioteca S9)

fn con_ia() -> Application {
    app::testing::configure()
        .with_envs([
            ("QVAC_URL", "https://ia.prueba/v1"),
            ("QVAC_API_KEY", "CLAVE-DE-PRUEBA"),
            ("QVAC_MODELO", "modelo-de-prueba"),
        ])
        .create()
}

/// Guarda con la plantilla la explicación de la combinación de la vivienda `i`, en la versión
/// activa más `otra_version`.
async fn explicacion_de(i: &Value, estado: app::models::EstadoExplicacion, otra_version: i64) -> laravel::Result<()> {
    use app::models::Explicacion;
    use app::services::explicaciones;
    use laravel::db::Json as JsonColumna;
    use laravel::model::create;

    let actual = laravel::resolve::<Panel>().await?.actual();
    let c = explicaciones::de_vivienda(actual.motor().unwrap(), i["z"].as_str().unwrap(), i["n"].as_str().unwrap(), i["me"].as_str().unwrap()).unwrap();
    let r = explicaciones::con_plantilla(&c, explicaciones::SIN_SERVIDOR, std::time::Instant::now());
    create!(Explicacion {
        version: actual.v + otra_version, clave: c.clave(), estado, contenido: JsonColumna(explicaciones::contenido(&c, &r)),
        modelo: None::<String>, origen: None::<String>, ms: 0, aprobada_por: None::<u64>, aprobada_en: Some(laravel::now()),
    })
    .await?;
    Ok(())
}

async fn mi_vivienda(app: &Application, i: &Value) -> Value {
    let response = app
        .post("/api/vivienda")
        .json(json!({ "acepta": true, "direccion": i["dir"], "clave": i["cl"] }))
        .await;
    response.assert_ok();
    response.json()
}

#[laravel::test(app = con_ia)]
async fn la_explicacion_aprobada_llega_llena_y_sin_llamar_al_modelo(app: Application) -> laravel::Result<()> {
    use app::models::EstadoExplicacion;
    use laravel::http::client;

    let planeacion = User::factory().con_rol(Rol::Planeacion).create().await?;
    app.post("/api/ia").acting_as(&planeacion).json(json!({ "encendida": true })).await.assert_ok();
    let http = client::fake().prevent_stray_requests();
    let inm = inmuebles(&app, Rol::Planeacion).await?;
    let i = unica(&inm);

    assert!(mi_vivienda(&app, i).await.get("explicacion").is_none(), "sin aprobada, la respuesta de hoy");
    explicacion_de(i, EstadoExplicacion::Borrador, 0).await?;
    explicacion_de(i, EstadoExplicacion::Aprobada, 1).await?;
    assert!(mi_vivienda(&app, i).await.get("explicacion").is_none(), "ni un borrador ni otra versión");

    explicacion_de(i, EstadoExplicacion::Aprobada, 0).await?;
    let r = mi_vivienda(&app, i).await;
    let e = &r["explicacion"];
    let resumen = e["resumen"].as_str().unwrap();
    assert!(resumen.contains(i["b"].as_str().unwrap()), "{resumen}");
    // Como el resto de la app (`toLocaleString('es-CO')` con un decimal): «83,7».
    let puntaje = format!("{:.1}", i["p"].as_f64().unwrap()).replace('.', ",");
    assert!(resumen.contains(&puntaje), "{resumen}");
    assert!(!resumen.contains(&i["p"].to_string()), "{resumen}");
    for t in std::iter::once(resumen).chain(e["por_que"].as_array().unwrap().iter().map(|p| p.as_str().unwrap())) {
        assert!(!t.contains('{') && !t.contains('}'), "quedan llaves: {t}");
    }
    assert_eq!(e["con_ia"], false);
    assert!(!e["acciones"].as_array().unwrap().is_empty());
    sin_datos_personales(&r);
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn con_la_ia_apagada_la_explicacion_aprobada_sigue_visible(app: Application) -> laravel::Result<()> {
    use app::models::EstadoExplicacion;
    use laravel::http::client;

    let http = client::fake().prevent_stray_requests();
    let inm = inmuebles(&app, Rol::Planeacion).await?;
    let i = unica(&inm);
    explicacion_de(i, EstadoExplicacion::Aprobada, 0).await?;

    let r = mi_vivienda(&app, i).await;
    assert!(r["explicacion"]["resumen"].is_string());
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn una_vivienda_con_otra_medida_que_su_zona_recibe_la_explicacion_de_su_medida(app: Application) -> laravel::Result<()> {
    use app::models::{EstadoExplicacion, Explicacion};
    use app::services::explicaciones::{self, Combinacion};
    use laravel::db::Json as JsonColumna;
    use laravel::model::create;

    let inm = inmuebles(&app, Rol::Planeacion).await?;
    let actual = laravel::resolve::<Panel>().await?.actual();
    let motor = actual.motor().unwrap();
    let principal = |z: &str| motor.plan.zonas.iter().find(|p| p.zona == z).unwrap().medida.clone();
    let i = inm
        .iter()
        .find(|i| {
            i["me"].as_str().is_some_and(|me| me != principal(i["z"].as_str().unwrap()))
                && inm.iter().filter(|j| j["dir"] == i["dir"]).count() == 1
        })
        .expect("en el ejemplo hay viviendas con otra medida que la de su zona");
    let propia = explicaciones::de_vivienda(motor, i["z"].as_str().unwrap(), i["n"].as_str().unwrap(), i["me"].as_str().unwrap()).unwrap();
    assert_eq!(propia.medida, i["me"].as_str().unwrap());
    let de_la_zona = Combinacion { medida: principal(i["z"].as_str().unwrap()), ..propia.clone() };

    for (c, por_que) in [(&de_la_zona, "Texto de la zona."), (&propia, "Texto de su medida.")] {
        let mut r = explicaciones::con_plantilla(c, explicaciones::SIN_SERVIDOR, std::time::Instant::now());
        r.texto.por_que = vec![por_que.to_owned()];
        create!(Explicacion {
            version: actual.v, clave: c.clave(), estado: EstadoExplicacion::Aprobada, contenido: JsonColumna(explicaciones::contenido(c, &r)),
            modelo: None::<String>, origen: None::<String>, ms: 0, aprobada_por: None::<u64>, aprobada_en: Some(laravel::now()),
        })
        .await?;
    }
    let r = mi_vivienda(&app, i).await;
    assert_eq!(r["explicacion"]["por_que"], json!(["Texto de su medida."]));
    Ok(())
}
