//! Avisos por SMS con Telnyx. El aviso se calcula para los hogares de la zona que aceptaron
//! notificaciones, pero el SMS real solo va a los celulares de prueba del equipo
//! (`TELNYX_DESTINOS_PRUEBA`): nunca a los teléfonos de los hogares (Ley 1581).

use laravel::http::client;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::sms::{self, Message};
use serde_json::Value;

use crate::config::avisos::Avisos;
use crate::models::{Aviso, AvisoEnvio, EstadoAviso, EstadoEnvio, NivelAviso, OrigenAviso, Rol};
use crate::services::panel::Panel;

/// Nombre de la tarea que revisa Condición de hoy cada hora.
pub const TAREA: &str = "avisos-automaticos";

/// Sin aviso automático nuevo para la misma zona y nivel antes de esto.
const SIN_REPETIR_HORAS: i64 = 12;

/// Condición de hoy con Open-Meteo y NASA POWER encendidas (la vista por defecto de la pestaña).
pub const CONDICION: &str = "11";

/// Variantes de Condición de hoy según las fuentes encendidas (Open-Meteo, NASA POWER).
pub const CONDICIONES: [&str; 4] = ["00", "01", "10", "11"];

/// Lo que el aviso necesita de una zona: solo agregados, nunca hogares.
#[derive(Debug, Clone)]
pub struct Zona {
    pub id: String,
    pub nombre: String,
    pub tipo: String,
    /// Hogares de la zona que aceptaron notificaciones.
    pub hogares: i64,
    pub nivel_hoy: NivelAviso,
    pub resumen_hoy: Option<String>,
}

impl Zona {
    /// La zona con el nivel de Condición de hoy de la variante `condicion` (ver [`CONDICIONES`]).
    pub fn de(panel: &Panel, id: &str, condicion: &str) -> Option<Self> {
        let actual = panel.actual();
        let datos = actual.vista(Rol::Planeacion);
        let z = datos["zonas"].get(id)?;
        let hoy = condicion_hoy(datos, condicion).find(|c| c["id_zona"] == id);

        Some(Self {
            id: id.to_owned(),
            nombre: z["nom"].as_str().unwrap_or(id).to_owned(),
            tipo: z["tipo"].as_str().unwrap_or_default().to_owned(),
            hogares: z["acep"].as_i64().unwrap_or(0),
            nivel_hoy: hoy.map_or(NivelAviso::Normal, |c| nivel(&c["nivel"])),
            resumen_hoy: hoy.and_then(|c| c["resumen"].as_str()).map(str::to_owned),
        })
    }
}

/// Anota el aviso y, fuera del modo registro, manda un SMS a cada celular de prueba. `propio` es
/// el `sms` de un boletín publicado («Usar como aviso»); sin él, el texto lo arma el servidor.
pub async fn enviar(
    zona: &Zona,
    nivel: NivelAviso,
    origen: OrigenAviso,
    motivo: Option<String>,
    user_id: Option<u64>,
    propio: Option<String>,
) -> laravel::Result<(Aviso, Vec<AvisoEnvio>)> {
    let destinos = laravel::config().section::<Avisos>().destinos();
    enviar_a(zona, nivel, origen, motivo, user_id, destinos, propio).await
}

async fn enviar_a(
    zona: &Zona,
    nivel: NivelAviso,
    origen: OrigenAviso,
    motivo: Option<String>,
    user_id: Option<u64>,
    destinos: Vec<String>,
    propio: Option<String>,
) -> laravel::Result<(Aviso, Vec<AvisoEnvio>)> {
    let config = laravel::config().section::<Avisos>().clone();
    let texto = propio.map_or_else(|| texto(zona, nivel), |t| gsm(&t));

    let mut aviso = create!(Aviso {
        zona: zona.id.clone(),
        nivel: nivel,
        origen: origen,
        motivo: motivo,
        texto: texto.clone(),
        hogares: zona.hogares,
        destinatarios: destinos.len() as i64,
        estado: EstadoAviso::Registro,
        user_id: user_id,
    })
    .await?;
    if config.modo_registro() {
        return Ok((aviso, Vec::new()));
    }

    let desde = config.desde.clone().unwrap_or_default();
    let mut envios = Vec::with_capacity(destinos.len());
    for destino in &destinos {
        let enviado = sms::to(destino.as_str())
            .sender("telnyx")
            .send(Message::new(texto.as_str()).from(desde.as_str()))
            .await;
        let (estado, telnyx_id, error) = match enviado {
            Ok(sms) => (EstadoEnvio::Enviado, sms.id().map(str::to_owned), None),
            Err(e) => (
                if sin_respuesta(&e) {
                    EstadoEnvio::Incierto
                } else {
                    EstadoEnvio::Error
                },
                None,
                Some(e.to_string().chars().take(300).collect::<String>()),
            ),
        };
        envios.push(
            create!(AvisoEnvio {
                aviso_id: aviso.id,
                destino: enmascarar(destino),
                estado: estado,
                telnyx_id: telnyx_id,
                error: error,
            })
            .await?,
        );
    }

    let estado = if envios.iter().any(|e| e.estado == EstadoEnvio::Enviado) {
        EstadoAviso::Enviado
    } else {
        EstadoAviso::Error
    };
    update!(aviso { estado: estado }).await?;
    Ok((aviso, envios))
}

/// Tarea de cada hora: un aviso por zona en Alerta en Condición de hoy, sin repetir la misma
/// zona y nivel en 12 h. Devuelve cuántos avisos salieron; falla si fallaron todas las zonas.
pub async fn automaticos() -> laravel::Result<usize> {
    if !laravel::config().section::<Avisos>().automaticos {
        return Ok(0);
    }

    let panel = laravel::resolve::<Panel>().await?;
    let en_alerta: Vec<String> = {
        let actual = panel.actual();
        condicion_hoy(actual.vista(Rol::Planeacion), CONDICION)
            .filter(|c| nivel(&c["nivel"]) == NivelAviso::Alerta)
            .filter_map(|c| c["id_zona"].as_str().map(str::to_owned))
            .collect()
    };

    let mut enviados = 0;
    let mut fallidas = 0;
    for id in &en_alerta {
        match avisar_si_toca(&panel, id).await {
            Ok(true) => enviados += 1,
            Ok(false) => {}
            Err(error) => {
                fallidas += 1;
                tracing::error!("Aviso automático de la zona {id} falló: {error}");
            }
        }
    }
    if fallidas > 0 && fallidas == en_alerta.len() {
        return Err(laravel::Error::msg(format!(
            "Fallaron los avisos automáticos de las {fallidas} zonas en Alerta."
        )));
    }
    Ok(enviados)
}

/// En 12 h, un aviso automático que llegó a algún celular frena la zona; en modo registro, uno
/// anotado. Si el anterior falló, solo se reintentan los celulares con un error claro de Telnyx:
/// los que pudieron recibirlo (sin respuesta) no se repiten...
async fn avisar_si_toca(panel: &Panel, id: &str) -> laravel::Result<bool> {
    let config = laravel::config().section::<Avisos>().clone();
    let desde = laravel::now().minus(SIN_REPETIR_HORAS.hours()).timestamp();
    let previos = Aviso::query()
        .filter(
            Aviso::zona.eq(id)
                & Aviso::nivel.eq(NivelAviso::Alerta)
                & Aviso::origen.eq(OrigenAviso::Automatico)
                & Aviso::created_at.gt(desde),
        )
        .get()
        .await?;
    let frena = if config.modo_registro() {
        EstadoAviso::Registro
    } else {
        EstadoAviso::Enviado
    };
    if previos.iter().any(|a| a.estado == frena) {
        return Ok(false);
    }
    let Some(zona) = Zona::de(panel, id, CONDICION) else {
        return Ok(false);
    };

    let mut destinos = config.destinos();
    let fallidos: Vec<u64> = previos
        .iter()
        .filter(|a| a.estado == EstadoAviso::Error)
        .map(|a| a.id)
        .collect();
    if !fallidos.is_empty() {
        let recibidos: Vec<String> = AvisoEnvio::query()
            .filter(AvisoEnvio::aviso_id.is_in(fallidos) & AvisoEnvio::estado.ne(EstadoEnvio::Error))
            .get()
            .await?
            .into_iter()
            .map(|e| e.destino)
            .collect();
        destinos.retain(|d| !recibidos.contains(&enmascarar(d)));
        if destinos.is_empty() {
            tracing::warn!(
                "Aviso automático de la zona {id} sin reintento: solo quedan celulares inciertos (Telnyx pudo haberlo aceptado)."
            );
            return Ok(false);
        }
    }

    enviar_a(
        &zona,
        NivelAviso::Alerta,
        OrigenAviso::Automatico,
        zona.resumen_hoy.clone(),
        None,
        destinos,
        None,
    )
    .await?;
    Ok(true)
}

/// Un timeout o un 2xx ilegible pudo dejar el SMS aceptado; un fallo al conectar (DNS, TLS,
/// conexión rechazada) no salió del servidor y se reintenta...
fn sin_respuesta(error: &laravel::Error) -> bool {
    error
        .downcast_ref::<client::Error>()
        .is_some_and(|e| e.is_timeout() || matches!(e, client::Error::Decode(_)))
}

/// Texto corto (≤ 160, GSM-7) con zona, nivel y qué hacer. Sin datos personales.
pub fn texto(zona: &Zona, nivel: NivelAviso) -> String {
    let etiqueta = match nivel {
        NivelAviso::Alerta => "ALERTA",
        NivelAviso::Atencion => "ATENCION",
        NivelAviso::Normal => "AVISO",
    };
    let que_hacer = match zona.tipo.as_str() {
        "inundacion" => "Alejese de cauces y suba a zona alta.",
        "deslizamiento" => "Vigile grietas y salga si el terreno se mueve.",
        "incendio_forestal" => "No haga quemas y tenga lista la salida.",
        _ => "Siga las indicaciones de su alcaldia.",
    };
    let nombre: String = gsm(&zona.nombre).chars().take(40).collect();

    format!(
        "Previene {etiqueta}: {nombre} ({}). {que_hacer} Prueba: llegaria a {} hogares.",
        zona.id, zona.hogares
    )
}

fn condicion_hoy<'a>(datos: &'a Value, condicion: &str) -> impl Iterator<Item = &'a Value> {
    datos["cond"]["var"][condicion].as_array().into_iter().flatten()
}

fn nivel(v: &Value) -> NivelAviso {
    match v.as_str() {
        Some("alerta") => NivelAviso::Alerta,
        Some("atencion") => NivelAviso::Atencion,
        _ => NivelAviso::Normal,
    }
}

/// Las vocales con tilde (salvo la é) no están en GSM-7 y harían el SMS de 70 caracteres...
pub fn gsm(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            'Á' => 'A',
            'Í' => 'I',
            'Ó' => 'O',
            'Ú' => 'U',
            c => c,
        })
        .collect()
}

/// Solo los últimos 4 dígitos del celular de prueba quedan en la base.
fn enmascarar(numero: &str) -> String {
    let digitos: Vec<char> = numero.chars().filter(char::is_ascii_digit).collect();
    let fin: String = digitos[digitos.len().saturating_sub(4)..].iter().collect();
    format!("***{fin}")
}
