use std::process::Command;
use crate::raw::{PageData, Rect, TextSpan};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OcrLanguage {
    German,
    English,
    GermanAndEnglish,
}

impl OcrLanguage {
    pub fn as_tesseract_str(&self) -> &'static str {
        match self {
            OcrLanguage::German => "deu",
            OcrLanguage::English => "eng",
            OcrLanguage::GermanAndEnglish => "deu+eng",
        }
    }
}

pub struct OcrAvailability {
    pub is_available: bool,
    pub available_languages: Vec<String>,
    pub details: String,
}

pub fn check_ocr_availability() -> OcrAvailability {
    let output = Command::new("tesseract").arg("--list-langs").output();

    match output {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let langs: Vec<String> = stdout
                .lines()
                .skip(1) // Skip "List of available languages:"
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            OcrAvailability {
                is_available: true,
                available_languages: langs,
                details: "Tesseract binary found on PATH".to_string(),
            }
        }
        _ => {
            // Check library
            let lib_exists = std::path::Path::new("/usr/lib64/libtesseract.so.5").exists()
                || std::path::Path::new("/usr/lib/x86_64-linux-gnu/libtesseract.so.5").exists();
            OcrAvailability {
                is_available: false,
                available_languages: Vec::new(),
                details: if lib_exists {
                    "Tesseract shared library present, but CLI binary not in PATH".to_string()
                } else {
                    "Tesseract not detected".to_string()
                },
            }
        }
    }
}

pub fn is_scanned_page(page: &PageData) -> bool {
    let total_chars: usize = page.spans.iter().map(|s| s.text.trim().len()).sum();
    if total_chars < 30 {
        // Check if there is an image covering a large part of the page
        if !page.images.is_empty() {
            return true;
        }
    }
    false
}

pub fn perform_ocr_on_image(
    image_bytes: &[u8],
    language: OcrLanguage,
) -> Result<Vec<TextSpan>, String> {
    use std::io::Write;
    let mut temp_img = tempfile::Builder::new()
        .suffix(".png")
        .tempfile()
        .map_err(|e| format!("Failed to create temp image: {}", e))?;
    temp_img.write_all(image_bytes).map_err(|e| e.to_string())?;

    let output_prefix = tempfile::Builder::new()
        .prefix("ocr_out")
        .tempfile()
        .map_err(|e| e.to_string())?;
    let prefix_path = output_prefix.path().to_string_lossy().to_string();

    let status = Command::new("tesseract")
        .arg(temp_img.path())
        .arg(&prefix_path)
        .arg("-l")
        .arg(language.as_tesseract_str())
        .status()
        .map_err(|e| format!("Failed to run tesseract: {}", e))?;

    if !status.success() {
        return Err("Tesseract OCR execution failed".to_string());
    }

    let txt_path = format!("{}.txt", prefix_path);
    let content = std::fs::read_to_string(&txt_path).unwrap_or_default();
    let _ = std::fs::remove_file(&txt_path);

    let mut spans = Vec::new();
    let mut current_y = 50.0;
    for line in content.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            spans.push(TextSpan {
                text: trimmed.to_string(),
                bbox: Rect::new(50.0, current_y, 500.0, current_y + 14.0),
                font_name: "OCR-Default".to_string(),
                font_size: 11.0,
                is_bold: false,
                is_italic: false,
                is_monospace: false,
            });
            current_y += 18.0;
        }
    }

    Ok(spans)
}
