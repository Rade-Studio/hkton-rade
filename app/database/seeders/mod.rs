use laravel::db::seeder;
use laravel::model::create;

use crate::config::panel::UsuariosDemo;
use crate::models::{Rol, User};

const CLAVE_DE_DESARROLLO: &str = "password";

/// Un usuario de demostración por rol. Las contraseñas salen de `DEMO_CLAVE_*`
/// (por defecto `password`, que en producción se rechaza). Se puede correr en cada
/// despliegue: si el correo ya existe, actualiza su nombre, rol y contraseña.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let claves = laravel::config().section::<UsuariosDemo>().clone();
    let usuarios = [
        (
            "Planeación",
            "planeacion@previene.test",
            Rol::Planeacion,
            "DEMO_CLAVE_PLANEACION",
            &claves.planeacion,
        ),
        (
            "Campo",
            "campo@previene.test",
            Rol::Campo,
            "DEMO_CLAVE_CAMPO",
            &claves.campo,
        ),
        (
            "Ciudadanía",
            "publico@previene.test",
            Rol::Publico,
            "DEMO_CLAVE_PUBLICO",
            &claves.publico,
        ),
    ];

    if laravel::config().app.env.is_production() {
        for (_, _, _, variable, clave) in &usuarios {
            if clave.as_str() == CLAVE_DE_DESARROLLO {
                return Err(laravel::Error::msg(format!(
                    "En producción define {variable} con una contraseña propia; «{CLAVE_DE_DESARROLLO}» solo vale en desarrollo."
                )));
            }
        }
    }

    for (nombre, email, rol, _, clave) in usuarios {
        User::update_or_create(
            User::email.eq(email),
            create!(User {
                name: nombre,
                email_verified_at: laravel::now(),
                password: clave.as_str(),
                rol: rol,
                ..
            }),
        )
        .await?;
    }

    Ok(())
}
