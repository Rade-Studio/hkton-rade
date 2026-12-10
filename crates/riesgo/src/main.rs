//! CLI: `riesgo --datos <dir> --salida <dir>`

use riesgo::{Pesos, calcular, planear, robustez, salidas};
use std::path::PathBuf;

fn main() -> Result<(), riesgo::Error> {
    let mut datos = PathBuf::from("docs/sample_datos_reto_prevencion");
    let mut salida = PathBuf::from("salidas");
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--datos" => datos = args.next().ok_or("falta valor para --datos")?.into(),
            "--salida" => salida = args.next().ok_or("falta valor para --salida")?.into(),
            "-h" | "--help" => {
                println!("uso: riesgo [--datos DIR] [--salida DIR]");
                return Ok(());
            }
            otro => return Err(format!("argumento desconocido: {otro}").into()),
        }
    }

    let pesos = Pesos::default();
    let (d, calidad, mut resultados) = calcular(&datos, &pesos)?;
    let plan = planear(&d, &mut resultados, &pesos);
    let ind = salidas::escribir_todo(&salida, &d, &calidad, &resultados, &plan, &pesos)?;
    let rob = robustez::analizar(
        &resultados,
        &calidad,
        &pesos,
        robustez::SEMILLA,
        robustez::CORRIDAS,
        &robustez::Rangos::default(),
    );
    salidas::escribir_robustez(&salida, &rob)?;

    println!("Calidad de datos ({} filas leídas):", calidad.filas_leidas);
    for r in &calidad.reglas {
        println!("  {:<36} {:>4}", r.regla, r.conteo);
    }
    let t = &calidad.totales;
    println!(
        "Tras limpiar: {} inmuebles, {} hogares, {} personas ({} <5, {} mayores, {} discapacidad)",
        t.inmuebles, t.hogares, t.personas, t.menores_5, t.adultos_mayores, t.personas_discapacidad
    );

    let mut p: Vec<f64> = resultados.iter().map(|r| r.puntaje).collect();
    p.sort_by(f64::total_cmp);
    let q = |f: f64| p[((p.len() - 1) as f64 * f).round() as usize];
    println!(
        "Puntaje: min {:.1} p25 {:.1} p50 {:.1} p75 {:.1} p90 {:.1} max {:.1}",
        q(0.0),
        q(0.25),
        q(0.5),
        q(0.75),
        q(0.9),
        q(1.0)
    );
    for n in salidas::NIVELES {
        let c = &ind.por_nivel[n];
        println!(
            "  {:<8} {:>4} inmuebles {:>5} personas ({} <5, {} mayores, {} discapacidad)",
            n, c.inmuebles, c.personas, c.menores_5, c.adultos_mayores, c.discapacidad
        );
    }
    let mut zonas: Vec<_> = ind.por_zona.iter().collect();
    zonas.sort_by(|a, b| {
        b.por_nivel["critico"]
            .inmuebles
            .cmp(&a.por_nivel["critico"].inmuebles)
    });
    println!("Zonas con más críticos:");
    for z in zonas.iter().take(5) {
        println!(
            "  {} {:<45} {:>3} críticos",
            z.id_zona, z.nombre_zona, z.por_nivel["critico"].inmuebles
        );
    }
    println!(
        "Robustez ({} corridas, semilla {}): {} de {} críticos nunca bajan de alto",
        rob.corridas,
        rob.semilla,
        rob.criticos_nunca_bajan_de_alto,
        rob.resumen["critico"].total
    );
    println!("Salidas escritas en {}", salida.display());
    Ok(())
}
