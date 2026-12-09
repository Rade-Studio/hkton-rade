use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{telnyx_webhooks, vivienda};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/vivienda", vivienda::store);
    route.post("/telnyx/webhook", telnyx_webhooks::store);
}
