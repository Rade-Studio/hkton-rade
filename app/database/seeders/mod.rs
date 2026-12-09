use laravel::db::seeder;
use laravel::model::create;

use crate::config::panel::UsuariosDemo;
use crate::models::{Rol, User};

/// Un usuario de demostración por rol. Las contraseñas salen de `DEMO_CLAVE_*`
/// (por defecto `password`, solo para desarrollo).
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let claves = laravel::config().section::<UsuariosDemo>().clone();

    for (nombre, email, rol, clave) in [
        (
            "Planeación",
            "planeacion@previene.test",
            Rol::Planeacion,
            &claves.planeacion,
        ),
        ("Campo", "campo@previene.test", Rol::Campo, &claves.campo),
        ("Ciudadanía", "publico@previene.test", Rol::Publico, &claves.publico),
    ] {
        create!(User {
            name: nombre,
            email: email,
            email_verified_at: laravel::now(),
            password: clave.as_str(),
            rol: rol,
        })
        .await?;
    }

    Ok(())
}
