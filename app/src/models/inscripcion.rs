use laravel::model::model;
use laravel::time::Timestamp;

/// Un celular inscrito a los avisos por SMS de una zona o un barrio. Se guarda en E.164 (+57...)
/// y no se suma a los envíos reales: esos siguen yendo solo a los celulares de prueba.
#[model(table = "inscripciones")]
pub struct Inscripcion {
    pub id: u64,
    pub celular: String,
    pub zona: Option<String>,
    pub barrio: Option<String>,
    pub consentimiento_id: u64,
    pub creado_en: Timestamp,
    pub revocado_en: Option<Timestamp>,
}

/// Un celular de Colombia en E.164: 10 dígitos que empiezan por 3, con o sin +57, espacios o guiones.
pub fn normalizar_celular(texto: &str) -> Option<String> {
    let digitos: String = texto.chars().filter(char::is_ascii_digit).collect();
    let nacional = match digitos.len() {
        12 if digitos.starts_with("57") => &digitos[2..],
        10 => digitos.as_str(),
        _ => return None,
    };
    let sin_signos = texto.chars().all(|c| c.is_ascii_digit() || " +-().".contains(c));

    (nacional.starts_with('3') && sin_signos).then(|| format!("+57{nacional}"))
}

/// Para las listas: solo los últimos 4 dígitos.
pub fn enmascarar_celular(celular: &str) -> String {
    let n = celular.chars().count();
    format!("···{}", celular.chars().skip(n.saturating_sub(4)).collect::<String>())
}
