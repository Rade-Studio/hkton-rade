use laravel::config::Section;

/// Reinicio de la demostración (planes S7): sin `DEMO_REINICIO=true`, `POST /api/demo/reinicio` no existe.
#[derive(Debug, Clone, Section)]
pub struct Demo {
    #[env("DEMO_REINICIO", default = false)]
    pub reinicio: bool,
}
