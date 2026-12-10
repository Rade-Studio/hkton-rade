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
