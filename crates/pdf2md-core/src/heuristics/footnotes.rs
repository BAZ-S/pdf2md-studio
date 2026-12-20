use regex::Regex;
use crate::model::{FootnoteDef, Inline};
use super::columns::TextLine;

pub struct ExtractedFootnotes {
    pub definitions: Vec<FootnoteDef>,
    pub remaining_lines: Vec<TextLine>,
}

pub fn extract_page_footnotes(
    lines: Vec<TextLine>,
    page_height: f64,
    body_size: f64,
) -> ExtractedFootnotes {
    if lines.is_empty() {
        return ExtractedFootnotes {
            definitions: Vec::new(),
            remaining_lines: lines,
        };
    }

    let footnote_regex = Regex::new(r"^(?:\[?(\d{1,2}|\*|†)\]?[\.\)]?)\s+(.*)$").unwrap();
    let bottom_zone = page_height * 0.78;

    let mut remaining = Vec::new();
    let mut definitions = Vec::new();

    for line in lines {
        let is_in_bottom = line.bbox.y0 >= bottom_zone;
        let avg_size: f64 = line.spans.iter().map(|s| s.font_size).sum::<f64>() / line.spans.len() as f64;
        let text = line.text();
        let trimmed = text.trim();

        if is_in_bottom && avg_size < body_size && footnote_regex.is_match(trimmed) {
            if let Some(caps) = footnote_regex.captures(trimmed) {
                let label = caps.get(1).map(|m| m.as_str()).unwrap_or("1").to_string();
                let content = caps.get(2).map(|m| m.as_str()).unwrap_or("").to_string();
                definitions.push(FootnoteDef {
                    label,
                    inlines: vec![Inline::Text(content)],
                });
                continue;
            }
        }
        remaining.push(line);
    }

    ExtractedFootnotes {
        definitions,
        remaining_lines: remaining,
    }
}
