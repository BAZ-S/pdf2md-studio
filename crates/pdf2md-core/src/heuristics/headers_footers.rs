use regex::Regex;
use std::collections::HashSet;
use crate::raw::PageData;

pub struct HeaderFooterFilterResult {
    pub filtered_pages: Vec<PageData>,
    pub removed_words_count: usize,
    pub removed_count: usize,
}

pub fn filter_headers_and_footers(pages: Vec<PageData>) -> HeaderFooterFilterResult {
    if pages.is_empty() {
        return HeaderFooterFilterResult {
            filtered_pages: pages,
            removed_words_count: 0,
            removed_count: 0,
        };
    }

    let page_num_regex = Regex::new(
        r"(?i)^(?:Seite|Page)?\s*[-–—]?\s*\d+\s*(?:von|of|/)?\s*\d*\s*[-–—]?$"
    ).unwrap();

    let total_pages = pages.len();
    let mut recurring_header_texts: HashSet<String> = HashSet::new();
    let mut recurring_footer_texts: HashSet<String> = HashSet::new();

    if total_pages >= 2 {
        // Collect candidate texts in top 12% and bottom 12%
        let mut page_top_candidates: Vec<HashSet<String>> = Vec::new();
        let mut page_bottom_candidates: Vec<HashSet<String>> = Vec::new();

        for page in &pages {
            let mut top_set = HashSet::new();
            let mut bot_set = HashSet::new();
            let top_threshold = page.height * 0.12;
            let bot_threshold = page.height * 0.88;

            for span in &page.spans {
                let trimmed = span.text.trim().to_lowercase();
                if trimmed.is_empty() {
                    continue;
                }
                if span.bbox.y0 <= top_threshold {
                    top_set.insert(trimmed);
                } else if span.bbox.y0 >= bot_threshold {
                    bot_set.insert(trimmed);
                }
            }
            page_top_candidates.push(top_set);
            page_bottom_candidates.push(bot_set);
        }

        // Identify recurring texts appearing on at least 2 pages
        for (i, set_a) in page_top_candidates.iter().enumerate() {
            for text in set_a {
                let count = page_top_candidates.iter().skip(i + 1).filter(|s| s.contains(text)).count();
                if count >= 1 {
                    recurring_header_texts.insert(text.clone());
                }
            }
        }

        for (i, set_a) in page_bottom_candidates.iter().enumerate() {
            for text in set_a {
                let count = page_bottom_candidates.iter().skip(i + 1).filter(|s| s.contains(text)).count();
                if count >= 1 {
                    recurring_footer_texts.insert(text.clone());
                }
            }
        }
    }

    let mut removed_words_count = 0;
    let mut removed_count = 0;
    let mut filtered_pages = Vec::with_capacity(pages.len());

    for page in pages {
        let top_threshold = page.height * 0.12;
        let bot_threshold = page.height * 0.88;

        let mut kept_spans = Vec::new();
        // A bare number as the lowest text on the page is the page number, even if the
        // bottom margin is generous.
        let lowest = page.spans.iter().map(|s| s.bbox.y1).fold(f64::MIN, f64::max);

        for span in page.spans {
            let trimmed = span.text.trim();
            let lower = trimmed.to_lowercase();
            let in_top = span.bbox.y0 <= top_threshold;
            let in_bot = span.bbox.y0 >= bot_threshold;

            let is_lowest = total_pages >= 2 && span.bbox.y1 >= lowest - 1.0 && span.bbox.y0 >= page.height * 0.75;
            let is_page_num = (in_top || in_bot || is_lowest) && page_num_regex.is_match(trimmed);
            let is_recurring_header = in_top && recurring_header_texts.contains(&lower);
            let is_recurring_footer = in_bot && recurring_footer_texts.contains(&lower);

            if is_page_num || is_recurring_header || is_recurring_footer {
                let words = trimmed.split_whitespace().count();
                removed_words_count += words;
                removed_count += 1;
            } else {
                kept_spans.push(span);
            }
        }

        filtered_pages.push(PageData {
            page_number: page.page_number,
            width: page.width,
            height: page.height,
            spans: kept_spans,
            links: page.links,
            images: page.images,
        });
    }

    HeaderFooterFilterResult {
        filtered_pages,
        removed_words_count,
        removed_count,
    }
}
