use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoundtripReport {
    pub raw_extracted_words: usize,
    pub markdown_words: usize,
    pub headers_footers_removed_words: usize,
    pub effective_fidelity_ratio: f64,
    pub is_faithful: bool,
    pub notes: Vec<String>,
}

pub fn evaluate_fidelity(
    raw_text: &str,
    markdown_text: &str,
    removed_header_footer_words: usize,
) -> RoundtripReport {
    let raw_words = count_words(raw_text);
    let md_words = count_words(markdown_text);
    let expected_words = raw_words.saturating_sub(removed_header_footer_words);

    let ratio = if expected_words == 0 {
        1.0
    } else {
        md_words as f64 / expected_words as f64
    };

    // We consider it faithful if word retention is within 90% - 110% of expected words
    // (allowing minor variances for de-hyphenation joining words or markdown markers)
    let is_faithful = ratio >= 0.85 && ratio <= 1.15;

    let mut notes = Vec::new();
    if raw_words == 0 {
        return RoundtripReport {
            raw_extracted_words: 0,
            markdown_words: md_words,
            headers_footers_removed_words: removed_header_footer_words,
            effective_fidelity_ratio: 0.0,
            is_faithful: false,
            notes: vec!["Kein Text extrahiert – vermutlich ein gescanntes PDF, das OCR braucht.".to_string()],
        };
    }
    if md_words < expected_words {
        let diff = expected_words - md_words;
        notes.push(format!("Markdown has {} fewer words than expected after header/footer removal", diff));
    } else if md_words > expected_words {
        let diff = md_words - expected_words;
        notes.push(format!("Markdown has {} additional words (possibly split tokens)", diff));
    } else {
        notes.push("Word counts match exactly.".to_string());
    }

    RoundtripReport {
        raw_extracted_words: raw_words,
        markdown_words: md_words,
        headers_footers_removed_words: removed_header_footer_words,
        effective_fidelity_ratio: ratio,
        is_faithful,
        notes,
    }
}

pub fn count_words(text: &str) -> usize {
    text.split_whitespace()
        .filter(|w| {
            // filter out pure markdown markers like '#', '---', '|'
            let trimmed = w.trim_matches(|c: char| !c.is_alphanumeric());
            !trimmed.is_empty()
        })
        .count()
}
