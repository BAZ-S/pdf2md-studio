use base64::Engine;
use pdf2md_core::heuristics::ocr::{check_ocr_availability, OcrLanguage};
use pdf2md_core::markdown_writer::{render_markdown, MarkdownOptions};
use pdf2md_core::pdf_parser::{parse_pdf_bytes, ConversionOptions};
use pdf2md_core::stats::evaluate_fidelity;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;
use tiny_http::{Header, Method, Response, Server, StatusCode};

include!(concat!(env!("OUT_DIR"), "/embedded_assets.rs"));

const PORT: u16 = 48291;
const PING_BODY: &str = "pdftomd";

#[derive(Deserialize)]
struct ConvertRequest {
    #[serde(rename = "fileName")]
    file_name: String,
    #[serde(rename = "bytesBase64")]
    bytes_base64: String,
    #[serde(rename = "ocrLanguage")]
    ocr_language: Option<String>,
}

#[derive(Serialize)]
struct ConvertResponse {
    file_name: String,
    markdown: String,
    word_count: usize,
    total_pages: usize,
    fidelity_ratio: f64,
    is_faithful: bool,
    notes: Vec<String>,
}

#[derive(Serialize)]
struct OcrResponse {
    is_available: bool,
    available_languages: Vec<String>,
    details: String,
}

fn parse_ocr_language(lang: Option<&str>) -> OcrLanguage {
    match lang.unwrap_or("deu+eng").to_lowercase().as_str() {
        "deu" | "german" | "de" => OcrLanguage::German,
        "eng" | "english" | "en" => OcrLanguage::English,
        _ => OcrLanguage::GermanAndEnglish,
    }
}

fn get_mime_type(path: &Path) -> &'static str {
    match path.extension().and_then(|ext| ext.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

fn embedded_asset(path: &str) -> Option<&'static [u8]> {
    ASSETS.iter().find(|(name, _)| *name == path).map(|(_, bytes)| *bytes)
}

fn spawn_quiet(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

fn open_in_browser(url: &str) {
    let opened = if cfg!(target_os = "windows") {
        spawn_quiet("cmd", &["/C", "start", "", url])
    } else if cfg!(target_os = "macos") {
        spawn_quiet("open", &[url])
    } else {
        spawn_quiet("xdg-open", &[url]) || spawn_quiet("gio", &["open", url])
    };
    if !opened {
        println!("Browser konnte nicht automatisch geöffnet werden. Bitte {} manuell öffnen.", url);
    }
}

// True if another PDFtoMD instance already answers on the default port.
fn already_running() -> bool {
    let Ok(mut stream) = TcpStream::connect(("127.0.0.1", PORT)) else { return false };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    if stream.write_all(b"GET /api/ping HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n").is_err() {
        return false;
    }
    let mut reply = String::new();
    let _ = stream.read_to_string(&mut reply);
    reply.ends_with(PING_BODY)
}

fn main() {
    let no_browser = std::env::args().any(|arg| arg == "--no-browser");

    let server = match Server::http(("127.0.0.1", PORT)) {
        Ok(server) => server,
        Err(_) if already_running() => {
            let url = format!("http://127.0.0.1:{}", PORT);
            println!("PDFtoMD läuft bereits: {}", url);
            if !no_browser {
                open_in_browser(&url);
            }
            return;
        }
        Err(_) => Server::http("127.0.0.1:0").expect("Failed to bind local server"),
    };

    let server_port = server.server_addr().to_ip().map(|ip| ip.port()).unwrap_or(PORT);
    let app_url = format!("http://127.0.0.1:{}", server_port);
    println!("PDFtoMD läuft unter: {}", app_url);
    println!("Zum Beenden dieses Fenster schließen oder Strg+C drücken.");

    if !no_browser {
        open_in_browser(&app_url);
    }

    for mut request in server.incoming_requests() {
        let url = request.url().to_string();
        let method = request.method().clone();

        if method == Method::Get && url == "/api/ocr" {
            let ocr = check_ocr_availability();
            let json = serde_json::to_string(&OcrResponse {
                is_available: ocr.is_available,
                available_languages: ocr.available_languages,
                details: ocr.details,
            }).unwrap();
            let mut response = Response::from_string(json);
            response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
            let _ = request.respond(response);
            continue;
        }

        if method == Method::Post && url == "/api/convert" {
            let mut body_str = String::new();
            if request.as_reader().read_to_string(&mut body_str).is_ok() {
                if let Ok(req_data) = serde_json::from_str::<ConvertRequest>(&body_str) {
                    if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(&req_data.bytes_base64) {
                        let opts = ConversionOptions {
                            ocr_language: parse_ocr_language(req_data.ocr_language.as_deref()),
                            enable_ocr: true,
                            inline_images_base64: true,
                        };

                        // A malformed PDF must never take the whole app down.
                        let parsed = std::panic::catch_unwind(|| parse_pdf_bytes(&bytes, &opts))
                            .unwrap_or_else(|_| Err(pdf2md_core::pdf_parser::ConversionError::PdfError("Interner Fehler beim Lesen dieser PDF".to_string())));
                        match parsed {
                            Ok(model) => {
                                let md = render_markdown(&model, &MarkdownOptions::default());
                                let report = evaluate_fidelity(&model.to_plain_text(), &md, 0);
                                let resp_obj = ConvertResponse {
                                    file_name: req_data.file_name,
                                    markdown: md,
                                    word_count: report.markdown_words,
                                    total_pages: model.metadata.total_pages,
                                    fidelity_ratio: report.effective_fidelity_ratio.min(1.0),
                                    is_faithful: report.is_faithful,
                                    notes: report.notes,
                                };
                                let json = serde_json::to_string(&resp_obj).unwrap();
                                let mut response = Response::from_string(json);
                                response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
                                let _ = request.respond(response);
                                continue;
                            }
                            Err(e) => {
                                let err_json = serde_json::json!({ "error": e.to_string() }).to_string();
                                let mut response = Response::from_string(err_json).with_status_code(StatusCode(500));
                                response.add_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
                                let _ = request.respond(response);
                                continue;
                            }
                        }
                    }
                }
            }
            let _ = request.respond(Response::from_string("{\"error\":\"Invalid request\"}").with_status_code(StatusCode(400)));
            continue;
        }

        if method == Method::Get && url == "/api/ping" {
            let _ = request.respond(Response::from_string(PING_BODY));
            continue;
        }

        // Static files (embedded at build time), with SPA fallback to index.html
        let req_path = url.split('?').next().unwrap_or("/");
        let clean_path = if req_path == "/" { "index.html" } else { req_path.trim_start_matches('/') };
        let (asset_path, bytes) = match embedded_asset(clean_path) {
            Some(bytes) => (clean_path, Some(bytes)),
            None => ("index.html", embedded_asset("index.html")),
        };

        if let Some(bytes) = bytes {
            let mime = get_mime_type(Path::new(asset_path));
            let mut response = Response::from_data(bytes);
            response.add_header(Header::from_bytes(&b"Content-Type"[..], mime.as_bytes()).unwrap());
            let _ = request.respond(response);
            continue;
        }

        let _ = request.respond(Response::from_string("404 Not Found").with_status_code(StatusCode(404)));
    }
}
