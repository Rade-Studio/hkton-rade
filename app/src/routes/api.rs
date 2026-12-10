use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{inscripcion_bajas, inscripciones, reportes, telnyx_webhooks, vivienda};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/vivienda", vivienda::store);
    route
        .post("/inscripciones", inscripciones::store)
        .middleware(Throttle::per_minute(5).bucket("inscripciones"));
    route
        .post("/inscripciones/baja", inscripcion_bajas::store)
        .middleware(Throttle::per_minute(5).bucket("inscripcion-bajas"));
    route
        .post("/reportes", reportes::store)
        .middleware(Throttle::per_minute(5).bucket("reportes"));
    route.post("/telnyx/webhook", telnyx_webhooks::store);
}
