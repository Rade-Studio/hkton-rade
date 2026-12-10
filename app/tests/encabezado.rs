//! El encabezado que manda el servidor: título «Jiala» (nunca «Laravel») y el favicon de la diana.

use laravel::testing::prelude::*;

#[laravel::test]
async fn las_paginas_publicas_se_titulan_jiala_con_su_favicon(app: Application) {
    for ruta in ["/login", "/", "/publico", "/politica-de-datos"] {
        app.get(ruta)
            .await
            .assert_head()
            .title("Jiala")
            .link("icon", "/favicon.svg");
    }
}

#[laravel::test]
async fn el_favicon_se_sirve_aunque_la_ruta_de_secciones_lo_capture(app: Application) {
    // `/{seccion?}` atrapaba `/favicon.svg` antes que los archivos de `public/`, y respondía 404.
    for (ruta, tipo) in [("/favicon.svg", "image/svg+xml"), ("/favicon.ico", "image/x-icon")] {
        app.get(ruta).await.assert_ok().assert_header("content-type", tipo);
    }
}
