use std::collections::HashMap;
use crate::raw::PageData;
use super::columns::TextLine;

#[derive(Debug, Clone)]
pub struct HeadingCluster {
    pub min_size: f64,
    pub max_size: f64,
    pub level: u8,
}

pub fn determine_body_size(pages: &[PageData]) -> f64 {
    let mut size_weights: HashMap<u32, usize> = HashMap::new();

    for page in pages {
        for span in &page.spans {
            let chars_count = span.text.chars().filter(|c| !c.is_whitespace()).count();
            if chars_count > 0 && span.font_size > 4.0 {
                // Round font size to 1 decimal place (multiply by 10)
                let key = (span.font_size * 10.0).round() as u32;
                *size_weights.entry(key).or_insert(0) += chars_count;
            }
        }
    }

    if let Some((&best_key, _)) = size_weights.iter().max_by_key(|(_, &cnt)| cnt) {
        best_key as f64 / 10.0
    } else {
        11.0 // Standard fallback
    }
}

pub fn build_heading_clusters(pages: &[PageData], body_size: f64) -> Vec<HeadingCluster> {
    let mut sizes: Vec<f64> = Vec::new();

    for page in pages {
        for span in &page.spans {
            if span.font_size > body_size + 0.8 {
                let rounded = (span.font_size * 2.0).round() / 2.0;
                if !sizes.iter().any(|&s| (s - rounded).abs() < 0.3) {
                    sizes.push(rounded);
                }
            }
        }
    }

    // Sort descending (largest font first)
    sizes.sort_by(|a, b| b.total_cmp(a));

    let mut clusters = Vec::new();
    let mut current_level: u8 = 1;

    for size in sizes {
        clusters.push(HeadingCluster {
            min_size: size - 0.4,
            max_size: size + 0.4,
            level: current_level.min(5),
        });
        if current_level < 5 {
            current_level += 1;
        }
    }

    clusters
}

pub fn classify_heading(
    line: &TextLine,
    body_size: f64,
    clusters: &[HeadingCluster],
) -> Option<u8> {
    if line.spans.is_empty() {
        return None;
    }

    let text = line.text().trim().to_string();
    if text.is_empty() || text.len() > 140 {
        return None;
    }

    // A heading rarely ends with a period, unless it's an abbreviation
    if text.ends_with('.') && !text.ends_with(" GmbH.") && !text.ends_with(" e.V.") {
        return None;
    }

    let avg_size: f64 = line.spans.iter().map(|s| s.font_size).sum::<f64>() / line.spans.len() as f64;
    let all_bold = line.spans.iter().all(|s| s.is_bold || s.font_name.to_lowercase().contains("bold"));

    // Check cluster match
    for cluster in clusters {
        if avg_size >= cluster.min_size && avg_size <= cluster.max_size {
            return Some(cluster.level);
        }
    }

    // Size is significantly larger than body
    if avg_size >= body_size * 1.35 {
        return Some(1);
    } else if avg_size >= body_size * 1.18 {
        return Some(2);
    } else if avg_size >= body_size * 1.05 {
        return Some(3);
    }

    // Bold text at or slightly above body size with short standalone line
    let starts_like_title = text.chars().next().map_or(false, |c| c.is_uppercase() || c.is_numeric());
    if all_bold && starts_like_title && avg_size >= body_size - 0.2 && text.len() <= 60 && !text.contains('\n') {
        // H4 or H5
        return Some(4);
    }

    None
}
