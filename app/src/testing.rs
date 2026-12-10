use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            // Nunca SMS reales en las pruebas, aunque el .env tenga Telnyx configurado...
            ("TELNYX_API_KEY", ""),
            ("TELNYX_KEY", ""),
            ("TELNYX_FROM", ""),
            ("TELNYX_PERFIL", ""),
            ("TELNYX_DESTINOS_PRUEBA", ""),
            ("TELNYX_PUBLIC_KEY", ""),
            // Nunca el servidor de IA real en las pruebas: cada prueba que lo usa pone uno falso...
            ("QVAC_URL", ""),
            ("QVAC_API_KEY", ""),
            ("QVAC_MODELO", ""),
            ("QVAC_ORIGEN", "Servidor del reto"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}
