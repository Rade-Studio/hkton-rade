use laravel::config::sms::Telnyx;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::{Application, inertia, model};

use crate::config::panel::{LlaveApp, PanelConfig, Proxies};
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;
use crate::services::avisos;
use crate::services::panel::{Panel, llave_claves};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, env| {
            // El remitente de los avisos: TELNYX_API_KEY y, si está, el perfil «hkton-rade»...
            let mut telnyx = Telnyx::from_env(env);
            if let Some(perfil) = env.get::<String>("TELNYX_PERFIL").filter(|p| !p.trim().is_empty()) {
                telnyx = telnyx.messaging_profile_id(perfil);
            }
            config.sms.add_sender("telnyx", telnyx);
        })
        .with_ticks(|ticks, _| {
            // Corre dentro de `serve` (el CMD del Dockerfile): no hace falta cron ni schedule:run...
            ticks
                .every(1.hours(), revisar_avisos)
                .name(avisos::TAREA)
                .when(|host| host.is_server());
        })
        .with_services(|app| {
            app.singleton(async |app| {
                let llave = app.config().section::<LlaveApp>();
                let llave = llave_claves(llave.clave_visita.as_deref(), &llave.key);
                Panel::cargar(app.config().section::<PanelConfig>(), &llave).await
            });
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            if let Some(proxies) = &config.section::<Proxies>().confiables
                && let Err(error) = middleware.try_trust_proxies(proxies.split(',').map(str::trim))
            {
                tracing::warn!("TRUSTED_PROXIES inválido, no se confía en ningún proxy: {error}");
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

async fn revisar_avisos() -> laravel::Result<()> {
    avisos::automaticos().await.map(drop)
}

pub fn create() -> Application {
    configure().create()
}
