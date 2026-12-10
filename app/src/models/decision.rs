use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Rol;

/// Un presupuesto aprobado por Planeación con una estrategia. Append-only: no se edita ni se borra.
/// Montos en miles de pesos; `version` es la versión de datos activa al aprobar.
#[model(table = "decisiones")]
pub struct Decision {
    pub id: u64,
    pub version: i64,
    pub criterio: Criterio,
    pub monto: i64,
    pub gasto: i64,
    pub criticos_antes: i64,
    pub criticos_despues: i64,
    pub personas: i64,
    pub menores_5: i64,
    pub adultos_mayores: i64,
    pub discapacidad: i64,
    pub nota: Option<String>,
    pub user_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// La medida de una zona financiada por una decisión. `costo` en miles de pesos.
#[model(table = "intervenciones")]
pub struct Intervencion {
    pub id: u64,
    pub decision_id: u64,
    pub zona: String,
    pub medida: String,
    pub costo: i64,
    pub estado: EstadoIntervencion,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Un cambio de estado de una intervención. Append-only; `de` vacío es la creación.
#[model(table = "intervencion_eventos")]
pub struct IntervencionEvento {
    pub id: u64,
    pub intervencion_id: u64,
    pub de: Option<EstadoIntervencion>,
    pub a: EstadoIntervencion,
    pub nota: Option<String>,
    pub user_id: Option<u64>,
    pub created_at: Timestamp,
}

/// Estrategia de la decisión: en qué orden se financian las zonas del plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Criterio {
    Criticos,
    Vulnerables,
    CostoBeneficio,
}

impl Criterio {
    /// En el orden en que se muestran.
    pub const TODOS: [Criterio; 3] = [Criterio::Criticos, Criterio::Vulnerables, Criterio::CostoBeneficio];

    pub fn de(texto: &str) -> Option<Self> {
        Self::TODOS.into_iter().find(|c| c.clave() == texto)
    }

    pub fn clave(self) -> &'static str {
        match self {
            Criterio::Criticos => "criticos",
            Criterio::Vulnerables => "vulnerables",
            Criterio::CostoBeneficio => "costo_beneficio",
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Criterio::Criticos => "Más críticos primero",
            Criterio::Vulnerables => "Más vulnerables primero",
            Criterio::CostoBeneficio => "Mejor costo-beneficio",
        }
    }

    pub fn del_motor(self) -> riesgo::Criterio {
        match self {
            Criterio::Criticos => riesgo::Criterio::Criticos,
            Criterio::Vulnerables => riesgo::Criterio::Vulnerables,
            Criterio::CostoBeneficio => riesgo::Criterio::CostoBeneficio,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EstadoIntervencion {
    Aprobada,
    EnEjecucion,
    Cancelada,
    Verificada,
}

impl EstadoIntervencion {
    pub fn de(texto: &str) -> Option<Self> {
        [Self::Aprobada, Self::EnEjecucion, Self::Cancelada, Self::Verificada]
            .into_iter()
            .find(|e| e.clave() == texto)
    }

    pub fn clave(self) -> &'static str {
        match self {
            Self::Aprobada => "aprobada",
            Self::EnEjecucion => "en_ejecucion",
            Self::Cancelada => "cancelada",
            Self::Verificada => "verificada",
        }
    }

    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::Aprobada => "aprobada",
            Self::EnEjecucion => "en ejecución",
            Self::Cancelada => "cancelada",
            Self::Verificada => "verificada",
        }
    }

    /// Quién puede mover la intervención de `self` a `a`; `None` si la transición no existe (S10.6).
    pub fn quien_pasa_a(self, a: Self) -> Option<Rol> {
        match (self, a) {
            (Self::Aprobada, Self::EnEjecucion | Self::Cancelada) => Some(Rol::Planeacion),
            (Self::EnEjecucion, Self::Verificada) => Some(Rol::Campo),
            _ => None,
        }
    }

    /// Ocupa la zona: no se puede aprobar otra intervención en ella.
    pub fn es_activa(self) -> bool {
        self != Self::Cancelada
    }
}
