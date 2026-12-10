use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Quién usa la app: Planeación ve todo, Campo hace las visitas y el público solo ve agregados.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Rol {
    Planeacion,
    Campo,
    Publico,
}

impl Rol {
    /// Sin sesión, el visitante es público.
    pub fn de(user: Option<&User>) -> Self {
        user.map_or(Rol::Publico, |u| u.rol)
    }

    pub fn puede_ver(self, vista: Rol) -> bool {
        match self {
            Rol::Planeacion => true,
            Rol::Campo => matches!(vista, Rol::Campo | Rol::Publico),
            Rol::Publico => vista == Rol::Publico,
        }
    }

    /// Quien puede ver «Visitas de campo» (la vista de Campo) guarda y lista visitas.
    pub fn hace_visitas(self) -> bool {
        self.puede_ver(Rol::Campo)
    }
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub rol: Rol,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Qué vista del panel («Ver como») puede pedir cada quien.
pub struct PanelPolicy;

#[policy]
impl PanelPolicy {
    pub fn ver(user: Option<&User>, vista: &Rol) -> bool {
        Rol::de(user).puede_ver(*vista)
    }

    /// Subir, publicar y volver a una versión de los datos (Cargar datos).
    pub fn cargar(user: &User) -> bool {
        user.rol == Rol::Planeacion
    }

    /// Ver y enviar avisos por SMS.
    pub fn avisar(user: &User) -> bool {
        user.rol == Rol::Planeacion
    }

    /// Guardar y listar visitas de campo.
    pub fn visitar(user: &User) -> bool {
        user.rol.hace_visitas()
    }

    /// Ver estrategias y aprobar un presupuesto del plan.
    pub fn decidir(user: &User) -> bool {
        user.rol == Rol::Planeacion
    }

    /// Ver los reportes de la ciudadanía: Planeación y Campo.
    pub fn reportes(user: &User) -> bool {
        user.rol.hace_visitas()
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn con_rol(self, rol: Rol) -> Self {
        self.state(move |user, _| user.rol(rol))
    }
}
