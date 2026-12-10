//! El favicon. La ruta `/{seccion?}` atrapa `/favicon.svg` y `/favicon.ico` antes de que el
//! framework busque el archivo en `public/`, así que se sirven con rutas propias.

use laravel::http::File;

pub async fn svg() -> File {
    File::new(laravel::config().app.public_path("favicon.svg"))
}

pub async fn ico() -> File {
    File::new(laravel::config().app.public_path("favicon.ico"))
}
