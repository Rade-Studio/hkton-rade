use laravel::inertia::{self, Page, props};

use crate::models::POLITICA_VERSION;

/// «Política de tratamiento de datos» (Ley 1581), pública.
pub async fn show() -> Page {
    inertia::render("Politica", props! { version => POLITICA_VERSION })
}
