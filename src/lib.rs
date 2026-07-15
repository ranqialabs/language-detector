use serde::Serialize;
use whichlang::{Lang, detect_language};
use worker::*;

#[derive(Serialize)]
struct DetectResult {
    /// Código ISO 639-1 de 2 letras ("en", "pt").
    lang: &'static str,
    /// Código ISO 639-3 de 3 letras ("eng", "por"), como o whichlang expõe.
    lang3: &'static str,
}

/// whichlang só expõe o código ISO 639-3; mapeamos para o 639-1 de 2 letras
/// que o pipeline usa. O match é exaustivo — se o whichlang ganhar um idioma
/// novo, isto deixa de compilar até adicionarmos o caso.
fn iso_639_1(lang: Lang) -> &'static str {
    match lang {
        Lang::Ara => "ar",
        Lang::Cmn => "zh",
        Lang::Deu => "de",
        Lang::Eng => "en",
        Lang::Fra => "fr",
        Lang::Hin => "hi",
        Lang::Ita => "it",
        Lang::Jpn => "ja",
        Lang::Kor => "ko",
        Lang::Nld => "nl",
        Lang::Por => "pt",
        Lang::Rus => "ru",
        Lang::Spa => "es",
        Lang::Swe => "sv",
        Lang::Tur => "tr",
        Lang::Vie => "vi",
    }
}

const ALLOWED_ORIGINS: &[&str] = &[
    "http://localhost:3000",
    "http://localhost:5173",
    "https://ranqia.ai",
    "https://app.ranqia.ai",
    "https://new.ranqia.ai",
];

fn cors_for(req: &Request) -> Option<Cors> {
    let origin = req.headers().get("Origin").ok().flatten()?;
    ALLOWED_ORIGINS.contains(&origin.as_str()).then(|| {
        Cors::new()
            .with_origins([origin])
            .with_methods([Method::Get, Method::Options])
            .with_allowed_headers(["Content-Type"])
            .with_max_age(86400)
    })
}

fn apply(resp: Result<Response>, cors: &Option<Cors>) -> Result<Response> {
    match cors {
        Some(cors) => resp?.with_cors(cors),
        None => resp,
    }
}

#[event(fetch)]
async fn fetch(req: Request, _env: Env, _ctx: Context) -> Result<Response> {
    let cors = cors_for(&req);

    if req.method() == Method::Options {
        return apply(Ok(Response::empty()?.with_status(204)), &cors);
    }

    if req.method() != Method::Get {
        return apply(Response::error("Method Not Allowed", 405), &cors);
    }

    let text = match extract_text(&req) {
        Ok(text) => text,
        Err(response) => return apply(Ok(response), &cors),
    };

    let lang = detect_language(&text);
    apply(
        Response::from_json(&DetectResult {
            lang: iso_639_1(lang),
            lang3: lang.three_letter_code(),
        }),
        &cors,
    )
}

fn extract_text(req: &Request) -> std::result::Result<String, Response> {
    let url = req
        .url()
        .map_err(|_| Response::error("Bad Request", 400).unwrap())?;

    let text = url
        .query_pairs()
        .find(|(key, _)| key == "text")
        .map(|(_, value)| value.into_owned());

    match text {
        Some(t) if !t.trim().is_empty() => Ok(t),
        _ => Err(Response::error("Missing or empty 'text' query parameter", 400).unwrap()),
    }
}
