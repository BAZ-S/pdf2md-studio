use regex::Regex;

#[derive(Debug, Clone, PartialEq)]
pub enum ListMarkerType {
    Bullet,
    Checkbox(bool), // true = checked, false = unchecked
    Ordered(usize),
}

pub struct DetectedListMarker {
    pub marker_type: ListMarkerType,
    pub content_start_offset: usize,
}

pub fn detect_list_marker(text: &str) -> Option<DetectedListMarker> {
    let trimmed = text.trim_start();
    let leading_whitespace_len = text.len() - trimmed.len();

    if trimmed.is_empty() {
        return None;
    }

    // Checkbox items (e.g. ☐ or ☑)
    if trimmed.starts_with('☐') || trimmed.starts_with("\u{2610}") {
        let after = &trimmed['☐'.len_utf8()..];
        return Some(DetectedListMarker {
            marker_type: ListMarkerType::Checkbox(false),
            content_start_offset: leading_whitespace_len + '☐'.len_utf8() + (after.len() - after.trim_start().len()),
        });
    }
    if trimmed.starts_with('☑') || trimmed.starts_with("\u{2611}") {
        let after = &trimmed['☑'.len_utf8()..];
        return Some(DetectedListMarker {
            marker_type: ListMarkerType::Checkbox(true),
            content_start_offset: leading_whitespace_len + '☑'.len_utf8() + (after.len() - after.trim_start().len()),
        });
    }

    // Common bullet characters
    let bullet_chars = ['•', '●', '▪', '■', '–', '—', '▸', '►', '✔', '✓', '*'];
    for &b in &bullet_chars {
        if trimmed.starts_with(b) {
            let after = &trimmed[b.len_utf8()..];
            // Ensure there is a space or reasonable separation after bullet
            if after.starts_with(' ') || after.starts_with('\t') || after.chars().next().map_or(false, |c| c.is_alphanumeric()) {
                return Some(DetectedListMarker {
                    marker_type: ListMarkerType::Bullet,
                    content_start_offset: leading_whitespace_len + b.len_utf8() + (after.len() - after.trim_start().len()),
                });
            }
        }
    }

    // Dash bullet: "-" followed by space
    if trimmed.starts_with("- ") || trimmed.starts_with("-\t") {
        let after = &trimmed[2..];
        return Some(DetectedListMarker {
            marker_type: ListMarkerType::Bullet,
            content_start_offset: leading_whitespace_len + 2 + (after.len() - after.trim_start().len()),
        });
    }

    // Numbered patterns: "1. ", "1) ", "(1) ", "a) ", "Schritt 1: "
    let ordered_regex = Regex::new(r"^(?:(?:\(?(\d{1,3})[\.\)])|Schritt\s+(\d+):?)\s+").unwrap();
    if let Some(caps) = ordered_regex.captures(trimmed) {
        let full_match = caps.get(0).unwrap();
        let num_str = caps.get(1).or_else(|| caps.get(2)).map(|m| m.as_str()).unwrap_or("1");
        let num: usize = num_str.parse().unwrap_or(1);
        return Some(DetectedListMarker {
            marker_type: ListMarkerType::Ordered(num),
            content_start_offset: leading_whitespace_len + full_match.end(),
        });
    }

    // Lettered or roman sub-items: "(a) ", "b) ", "(iii) " – keep the label as text.
    let lettered_regex = Regex::new(r"^\(?(?:[a-zA-Z]|[ivx]{1,4})\)\s+\S").unwrap();
    if lettered_regex.is_match(trimmed) {
        return Some(DetectedListMarker {
            marker_type: ListMarkerType::Bullet,
            content_start_offset: leading_whitespace_len,
        });
    }

    None
}

pub fn calculate_indent_level(line_x0: f64, base_x0: f64) -> usize {
    let diff = line_x0 - base_x0;
    if diff <= 8.0 {
        0
    } else if diff <= 24.0 {
        1
    } else {
        2
    }
}
