//! Motor de riesgo de Territorio Previene.
//!
//! Flujo: [`cargar`] → [`limpiar`] → [`puntuar`] → [`planear`] → [`salidas::escribir_todo`].
//! La app web lo llama en memoria; el CLI `riesgo` genera los entregables en `salidas/`.

pub mod datos;
pub mod limpieza;
pub mod modelo;
pub mod plan;
pub mod salidas;

pub use datos::{Datos, Error, cargar};
pub use limpieza::{Calidad, limpiar};
pub use modelo::{Aporte, Componentes, Pesos, Resultado, puntuar};
pub use modelo::{Tipo, Variables};
pub use plan::{Banda, EfectoPresupuesto, Intervencion, Meta, Plan, PlanZona, planear, presupuesto};

use std::path::Path;

/// Todo el cálculo en una llamada: carga, limpia y puntúa.
pub fn calcular(
    dir_datos: &Path,
    pesos: &Pesos,
) -> Result<(Datos, Calidad, Vec<Resultado>), Error> {
    let (datos, calidad) = limpiar(cargar(dir_datos)?);
    let resultados = puntuar(&datos, pesos);
    Ok((datos, calidad, resultados))
}
