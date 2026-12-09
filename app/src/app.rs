use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::panel::{LlaveApp, PanelConfig, Proxies};
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;
use crate::services::panel::{Panel, llave_claves};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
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

pub fn create() -> Application {
    configure().create()
}
