//! El encabezado que manda el servidor: título «Aguatek» (nunca «Laravel») y el favicon de la gota.

use laravel::testing::prelude::*;

#[laravel::test]
async fn las_paginas_publicas_se_titulan_aguatek_con_su_favicon(app: Application) {
    for ruta in ["/login", "/", "/publico", "/politica-de-datos"] {
        app.get(ruta)
            .await
            .assert_head()
            .title("Aguatek")
            .link("icon", "/favicon.svg");
    }
}
