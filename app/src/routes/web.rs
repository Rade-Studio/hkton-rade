use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{Throttle, Timeout};
use laravel::prelude::*;

use crate::http::handlers::{
    avisos, favicon, boletin_publicaciones, boletin_retiros, boletines, carga_publicaciones, decision_actas, decision_boletines, cargas, decisiones, demo_reinicios, escenarios, estrategias, explicacion_aprobaciones, explicacion_generaciones, explicaciones, ia, intervencion_avances, intervenciones, panel, panel_datos, politica, reportes,
    segundas_opiniones, sessions,
    version_activaciones, versiones, visitas,
};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
    });

    // En el grupo web para leer la sesión: el rol decide qué datos salen...
    route.get("/api/panel", panel_datos::show);
    route.get("/api/escenarios", escenarios::index);
    route.post("/api/escenarios", escenarios::store);
    route.post("/api/cargas", cargas::store);
    route.post("/api/cargas/{n}/publicar", carga_publicaciones::store);
    route.get("/api/versiones", versiones::index);
    route.post("/api/versiones/{v}/activar", version_activaciones::store);
    route.get("/api/avisos", avisos::index);
    route
        .post("/api/avisos", avisos::store)
        .middleware(Throttle::per_minute(6).bucket("avisos"));
    route.get("/api/visitas", visitas::index);
    route
        .post("/api/visitas", visitas::store)
        .middleware(Throttle::per_minute(20).bucket("visitas"));
    route
        .get("/api/estrategias", estrategias::index)
        .middleware(Throttle::per_minute(60).bucket("estrategias"));
    route
        .post("/api/decisiones", decisiones::store)
        .middleware(Throttle::per_minute(6).bucket("decisiones"));
    route
        .get("/api/ia", ia::index)
        .middleware(Throttle::per_minute(60).bucket("ia-estado"));
    route
        .post("/api/ia", ia::store)
        .middleware(Throttle::per_minute(20).bucket("ia-interruptor"));
    route
        .post("/api/segunda-opinion", segundas_opiniones::store)
        .middleware(Throttle::per_minute(6).bucket("segunda-opinion"))
        // Más que el total de la consulta (120 s)...
        .middleware(Timeout::after(130.seconds()));
    route
        .get("/api/segunda-opinion/ultima", segundas_opiniones::show)
        .middleware(Throttle::per_minute(60).bucket("segunda-opinion-ultima"));
    route
        .post("/api/decisiones/{id}/boletines", decision_boletines::store)
        .middleware(Throttle::per_minute(3).bucket("boletines-redactar"))
        // Más que el presupuesto del lote (100 s): lo termina el lote, nunca el corte de 30 s...
        .middleware(Timeout::after(120.seconds()));
    route
        .post("/api/decisiones/{id}/acta", decision_actas::store)
        .middleware(Throttle::per_minute(3).bucket("actas-redactar"))
        // Una petición al modelo de hasta 60 s y un reintento; el presupuesto propio (120 s) pone la plantilla antes...
        .middleware(Timeout::after(130.seconds()));
    route
        .get("/api/decisiones/{id}/acta", decision_actas::show)
        .middleware(Throttle::per_minute(60).bucket("actas-ver"));
    route
        .get("/api/boletines", boletines::index)
        .middleware(Throttle::per_minute(60).bucket("boletines-lista"));
    route
        .patch("/api/boletines/{id}", boletines::update)
        .middleware(Throttle::per_minute(20).bucket("boletines-cambios"));
    route
        .post("/api/boletines/{id}/publicar", boletin_publicaciones::store)
        .middleware(Throttle::per_minute(20).bucket("boletines-cambios"));
    route
        .post("/api/boletines/{id}/retirar", boletin_retiros::store)
        .middleware(Throttle::per_minute(20).bucket("boletines-cambios"));
    route
        .post("/api/explicaciones/generar", explicacion_generaciones::store)
        .middleware(Throttle::per_minute(2).bucket("explicaciones-generar"))
        // Por encima del presupuesto de 90 s del lote: lo termina el presupuesto, no el marco...
        .middleware(Timeout::after(110.seconds()));
    route
        .get("/api/explicaciones", explicaciones::index)
        .middleware(Throttle::per_minute(60).bucket("explicaciones-lista"));
    route
        .post("/api/explicaciones/{id}/aprobar", explicacion_aprobaciones::store)
        .middleware(Throttle::per_minute(20).bucket("explicaciones-aprobar"));
    route.get("/api/intervenciones", intervenciones::index);
    route
        .post("/api/intervenciones/{id}/avanzar", intervencion_avances::store)
        .middleware(Throttle::per_minute(20).bucket("intervenciones"));
    route.get("/api/reportes", reportes::index);
    route
        .post("/api/demo/reinicio", demo_reinicios::store)
        .middleware(Throttle::per_minute(6).bucket("demo"));
    route.get("/politica-de-datos", politica::show);

    route.get("/favicon.svg", favicon::svg);
    route.get("/favicon.ico", favicon::ico);
    route.get("/{seccion?}", panel::show);

    route.fallback(async || laravel::abort(404));
}
