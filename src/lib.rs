use serde::Serialize;
use whatlang::detect;
use worker::*;

#[derive(Serialize)]
struct DetectResult {
    lang: String,
    script: String,
    confidence: f64,
    is_reliable: bool,
}

#[event(fetch)]
async fn fetch(req: Request, _env: Env, _ctx: Context) -> Result<Response> {
    if req.method() != Method::Get {
        return Response::error("Method Not Allowed", 405);
    }

    let text = match extract_text(&req) {
        Ok(text) => text,
        Err(response) => return Ok(response),
    };

    match detect(&text) {
        Some(info) => {
            let result = DetectResult {
                lang: info.lang().code().to_string(),
                script: info.script().to_string(),
                confidence: info.confidence(),
                is_reliable: info.is_reliable(),
            };
            Response::from_json(&result)
        }
        None => Response::error("Could not detect language", 422),
    }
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
