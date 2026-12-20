use base64::Engine;
use pdf2md_core::heuristics::ocr::{check_ocr_availability, OcrLanguage};
use pdf2md_core::markdown_writer::{render_markdown, MarkdownOptions};
use pdf2md_core::pdf_parser::{parse_pdf_bytes, parse_pdf_file, ConversionOptions};
use pdf2md_core::stats::evaluate_fidelity;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;

#[derive(Debug, Serialize, Deserialize)]
pub struct ConversionResponse {
    pub file_name: String,
    pub markdown: String,
    pub word_count: usize,
    pub total_pages: usize,
    pub fidelity_ratio: f64,
    pub is_faithful: bool,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OcrInfoResponse {
    pub is_available: bool,
    pub available_languages: Vec<String>,
    pub details: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExportFileItem {
    pub name: String,
    pub content: String,
}

fn parse_ocr_language(lang: &str) -> OcrLanguage {
    match lang.to_lowercase().as_str() {
        "deu" | "german" | "de" => OcrLanguage::German,
        "eng" | "english" | "en" => OcrLanguage::English,
        _ => OcrLanguage::GermanAndEnglish,
    }
}

#[tauri::command]
pub async fn get_ocr_info() -> Result<OcrInfoResponse, String> {
    let info = check_ocr_availability();
    Ok(OcrInfoResponse {
        is_available: info.is_available,
        available_languages: info.available_languages,
        details: info.details,
    })
}

#[tauri::command]
pub async fn read_pdf_file_base64(path: String) -> Result<String, String> {
    let bytes = fs::read(&path).map_err(|e| format!("Failed to read file: {}", e))?;
    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}

#[tauri::command]
pub async fn convert_pdf_path(
    path: String,
    ocr_language: String,
) -> Result<ConversionResponse, String> {
    tokio::task::spawn_blocking(move || {
        let file_name = std::path::Path::new(&path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "document.pdf".to_string());

        let options = ConversionOptions {
            ocr_language: parse_ocr_language(&ocr_language),
            enable_ocr: true,
            inline_images_base64: true,
        };

        let model = parse_pdf_file(&path, &options)
            .map_err(|e| format!("Parsing error: {}", e))?;

        let md_options = MarkdownOptions {
            inline_images_base64: true,
            custom_assets_dir: None,
        };

        let markdown = render_markdown(&model, &md_options);
        let plain = model.to_plain_text();
        let report = evaluate_fidelity(&plain, &markdown, 0);

        Ok(ConversionResponse {
            file_name,
            markdown,
            word_count: report.markdown_words,
            total_pages: model.metadata.total_pages,
            fidelity_ratio: report.effective_fidelity_ratio,
            is_faithful: report.is_faithful,
            notes: report.notes,
        })
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

#[tauri::command]
pub async fn convert_pdf_bytes(
    file_name: String,
    bytes_base64: String,
    ocr_language: String,
) -> Result<ConversionResponse, String> {
    tokio::task::spawn_blocking(move || {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(&bytes_base64)
            .map_err(|e| format!("Base64 decode error: {}", e))?;

        let options = ConversionOptions {
            ocr_language: parse_ocr_language(&ocr_language),
            enable_ocr: true,
            inline_images_base64: true,
        };

        let model = parse_pdf_bytes(&bytes, &options)
            .map_err(|e| format!("Parsing error: {}", e))?;

        let md_options = MarkdownOptions {
            inline_images_base64: true,
            custom_assets_dir: None,
        };

        let markdown = render_markdown(&model, &md_options);
        let plain = model.to_plain_text();
        let report = evaluate_fidelity(&plain, &markdown, 0);

        Ok(ConversionResponse {
            file_name,
            markdown,
            word_count: report.markdown_words,
            total_pages: model.metadata.total_pages,
            fidelity_ratio: report.effective_fidelity_ratio,
            is_faithful: report.is_faithful,
            notes: report.notes,
        })
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

#[tauri::command]
pub async fn export_markdown(path: String, content: String) -> Result<(), String> {
    fs::write(&path, content).map_err(|e| format!("Failed to write markdown: {}", e))
}

#[tauri::command]
pub async fn export_zip(zip_path: String, files: Vec<ExportFileItem>) -> Result<(), String> {
    let file = fs::File::create(&zip_path).map_err(|e| format!("Failed to create ZIP file: {}", e))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    for item in files {
        zip.start_file(&item.name, options)
            .map_err(|e| format!("Zip error for file {}: {}", item.name, e))?;
        zip.write_all(item.content.as_bytes())
            .map_err(|e| format!("Zip write error for file {}: {}", item.name, e))?;
    }

    zip.finish().map_err(|e| format!("Zip finalize error: {}", e))?;
    Ok(())
}
