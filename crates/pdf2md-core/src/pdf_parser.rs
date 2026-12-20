use std::path::Path;
use lopdf::{Document, Object, ObjectId};
use thiserror::Error;

use crate::heuristics::code_blocks::{try_detect_code_block, try_detect_numbered_listing, try_detect_syntax_listing};
use crate::heuristics::columns::segment_spans_into_reading_lines;
use crate::heuristics::footnotes::extract_page_footnotes;
use crate::heuristics::headers_footers::filter_headers_and_footers;
use crate::heuristics::headings::{build_heading_clusters, classify_heading, determine_body_size};
use crate::heuristics::inline::build_inlines_from_spans;
use crate::heuristics::lists::{calculate_indent_level, detect_list_marker, ListMarkerType};
use crate::heuristics::ocr::{check_ocr_availability, is_scanned_page, perform_ocr_on_image, OcrLanguage};
use crate::heuristics::paragraphs::{can_join_cross_page_paragraphs, merge_inlines_with_dehyphenation};
use crate::heuristics::tables::try_detect_table;
use crate::model::{Block, DocumentMetadata, DocumentModel, FootnoteDef, ListItem};
use crate::raw::{LinkAnnotation, PageData, Rect};
use crate::text_extract::extract_page_spans;

#[derive(Error, Debug)]
pub enum ConversionError {
    #[error("PDF parsing error: {0}")]
    PdfError(String),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("OCR error: {0}")]
    OcrError(String),
    #[error("Empty document")]
    EmptyDocument,
}

#[derive(Debug, Clone)]
pub struct ConversionOptions {
    pub ocr_language: OcrLanguage,
    pub enable_ocr: bool,
    pub inline_images_base64: bool,
}

impl Default for ConversionOptions {
    fn default() -> Self {
        Self {
            ocr_language: OcrLanguage::GermanAndEnglish,
            enable_ocr: true,
            inline_images_base64: false,
        }
    }
}

pub fn parse_pdf_file<P: AsRef<Path>>(
    path: P,
    options: &ConversionOptions,
) -> Result<DocumentModel, ConversionError> {
    let bytes = std::fs::read(path)?;
    parse_pdf_bytes(&bytes, options)
}

pub fn parse_pdf_bytes(
    bytes: &[u8],
    options: &ConversionOptions,
) -> Result<DocumentModel, ConversionError> {
    let doc = Document::load_mem(bytes).map_err(|e| ConversionError::PdfError(e.to_string()))?;
    let page_numbers = doc.get_pages();
    if page_numbers.is_empty() {
        return Err(ConversionError::EmptyDocument);
    }

    let mut raw_pages = Vec::with_capacity(page_numbers.len());
    let mut title = None;
    let mut author = None;

    if let Ok(info_id) = doc.trailer.get(b"Info").and_then(Object::as_reference) {
        if let Ok(info_dict) = doc.get_object(info_id).and_then(Object::as_dict) {
            if let Ok(t) = info_dict.get(b"Title").and_then(Object::as_str) {
                title = Some(String::from_utf8_lossy(t).to_string());
            }
            if let Ok(a) = info_dict.get(b"Author").and_then(Object::as_str) {
                author = Some(String::from_utf8_lossy(a).to_string());
            }
        }
    }

    for (page_num, &page_id) in &page_numbers {
        let page_data = parse_single_page(&doc, *page_num as usize, page_id, options)?;
        raw_pages.push(page_data);
    }

    let filter_result = filter_headers_and_footers(raw_pages);
    let filtered_pages = filter_result.filtered_pages;

    let body_size = determine_body_size(&filtered_pages);
    let heading_clusters = build_heading_clusters(&filtered_pages, body_size);

    let mut all_blocks = Vec::new();
    let mut all_footnotes: Vec<FootnoteDef> = Vec::new();

    // Documents set entirely in a typewriter face (invoices, plain-text dumps) contain no listings.
    let (mono_chars, all_chars) = filtered_pages.iter().flat_map(|p| p.spans.iter()).fold((0usize, 0usize), |acc, s| {
        let n = s.text.chars().count();
        (acc.0 + if s.is_monospace { n } else { 0 }, acc.1 + n)
    });
    let allow_code = mono_chars * 2 < all_chars;

    for page in filtered_pages {
        let (page_blocks, page_footnotes) = process_page_to_blocks(page, body_size, &heading_clusters, allow_code);
        all_blocks.extend(page_blocks);
        all_footnotes.extend(page_footnotes);
    }

    let merged_blocks = merge_cross_page_blocks(all_blocks);

    let model = DocumentModel {
        metadata: DocumentMetadata {
            title,
            author,
            total_pages: page_numbers.len(),
            detected_body_font_size: body_size,
        },
        blocks: merged_blocks,
        footnotes: all_footnotes,
    };

    Ok(model)
}

fn parse_single_page(
    doc: &Document,
    page_num: usize,
    page_id: ObjectId,
    options: &ConversionOptions,
) -> Result<PageData, ConversionError> {
    let page_dict = doc.get_object(page_id)
        .and_then(Object::as_dict)
        .map_err(|e| ConversionError::PdfError(e.to_string()))?;

    let (page_origin, page_width, page_height) = get_page_dimensions(doc, page_dict);

    let mut links = Vec::new();
    if let Ok(annots_arr) = page_dict.get(b"Annots").and_then(Object::as_array) {
        for annot_obj in annots_arr {
            if let Some(annot_dict) = resolve_dict(annot_obj, doc) {
                if annot_dict.get(b"Subtype").and_then(Object::as_name).map_or(false, |s| s == b"Link") {
                    if let (Ok(rect_arr), Some(action_dict)) = (
                        annot_dict.get(b"Rect").and_then(Object::as_array),
                        annot_dict.get(b"A").ok().and_then(|o| resolve_dict(o, doc)),
                    ) {
                        if let (Some(x0), Some(y0), Some(x1), Some(y1)) = (
                            get_num(rect_arr.get(0)),
                            get_num(rect_arr.get(1)),
                            get_num(rect_arr.get(2)),
                            get_num(rect_arr.get(3)),
                        ) {
                            if let Ok(uri_bytes) = action_dict.get(b"URI").and_then(Object::as_str) {
                                let uri = String::from_utf8_lossy(uri_bytes).to_string();
                                let top_y0 = page_height - y1;
                                let top_y1 = page_height - y0;
                                links.push(LinkAnnotation {
                                    bbox: Rect::new(x0, top_y0, x1, top_y1),
                                    uri,
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    let spans = extract_page_spans(doc, page_id, page_height, page_origin);
    let images = Vec::new();

    let mut page_data = PageData {
        page_number: page_num,
        width: page_width,
        height: page_height,
        spans,
        links,
        images,
    };

    if options.enable_ocr && is_scanned_page(&page_data) {
        let ocr_info = check_ocr_availability();
        if ocr_info.is_available {
            for img in &page_data.images {
                if let Ok(ocr_spans) = perform_ocr_on_image(&img.data, options.ocr_language) {
                    page_data.spans.extend(ocr_spans);
                }
            }
        }
    }

    Ok(page_data)
}

fn process_page_to_blocks(
    page: PageData,
    body_size: f64,
    heading_clusters: &[crate::heuristics::headings::HeadingCluster],
    allow_code: bool,
) -> (Vec<Block>, Vec<FootnoteDef>) {
    let ordered_lines = segment_spans_into_reading_lines(page.spans, page.width);

    let footnote_res = extract_page_footnotes(ordered_lines, page.height, body_size);
    let mut page_lines = footnote_res.remaining_lines;
    let footnotes = footnote_res.definitions;

    // Superscript numbers that have a footnote on this page become footnote references.
    for line in page_lines.iter_mut() {
        for span in line.spans.iter_mut() {
            let trimmed = span.text.trim();
            let Some(label) = trimmed.strip_prefix('^') else { continue };
            let label = label.trim_matches(['{', '}']);
            if footnotes.iter().any(|f| f.label == label) {
                let trailing = if span.text.ends_with(' ') { " " } else { "" };
                span.text = format!("[^{label}]{trailing}");
            }
        }
    }

    let pitch = typical_line_pitch(&page_lines, body_size);
    // (block, continues the previous paragraph)
    let mut tagged: Vec<(Block, bool)> = Vec::new();
    let mut paragraph_lines = 0usize;

    let mut i = 0;
    while i < page_lines.len() {
        let remaining = &page_lines[i..];

        // 1. Table candidate
        if let Some((table, consumed)) = try_detect_table(remaining) {
            tagged.push((
                Block::Table {
                    headers: table.headers,
                    rows: table.rows,
                    is_complex: table.is_complex,
                    raw_html: table.raw_html,
                },
                false,
            ));
            paragraph_lines = 0;
            i += consumed;
            continue;
        }

        // 2. Code block candidate
        if let Some((code_block, consumed)) = allow_code.then(|| try_detect_code_block(remaining)).flatten() {
            tagged.push((Block::CodeBlock { language: code_block.language, code: code_block.code }, false));
            paragraph_lines = 0;
            i += consumed;
            continue;
        }

        if let Some((listing, consumed)) =
            try_detect_numbered_listing(remaining).or_else(|| try_detect_syntax_listing(remaining, pitch))
        {
            tagged.push((Block::CodeBlock { language: listing.language, code: listing.code }, false));
            paragraph_lines = 0;
            i += consumed;
            continue;
        }

        let line = &remaining[0];

        // 3. List item candidate
        let line_text = line.text();
        // A wrapped paragraph line may happen to start with a dash ("… do\n- while").
        let dash_in_running_text = paragraph_lines > 0
            && i > 0
            && line_text.trim_start().starts_with(['-', '–', '—'])
            && {
                let prev = &page_lines[i - 1];
                let gap = line.bbox.y1 - prev.bbox.y1;
                let prev_text = prev.text();
                gap > 0.0
                    && gap <= pitch * 1.35
                    && (line.bbox.x0 - prev.bbox.x0).abs() <= 8.0
                    && !prev_text.trim_end().ends_with(['.', ':', '!', '?'])
            };
        if !dash_in_running_text && detect_list_marker(&line_text).is_some() {
            let mut list_items = Vec::new();
            let base_x0 = line.bbox.x0;
            let mut is_ordered = false;

            let mut j = i;
            while j < page_lines.len() {
                let curr_line = &page_lines[j];
                let curr_text = curr_line.text();
                let gap = if j > i { curr_line.bbox.y1 - page_lines[j - 1].bbox.y1 } else { 0.0 };
                if let Some(marker) = detect_list_marker(&curr_text) {
                    if curr_line.bbox.x0 < base_x0 - 3.0 {
                        break;
                    }
                    if let ListMarkerType::Ordered(_) = marker.marker_type {
                        is_ordered = true;
                    }
                    let indent = calculate_indent_level(curr_line.bbox.x0, base_x0);

                    // Strip the marker so the markdown writer does not duplicate it
                    let mut stripped_spans = curr_line.spans.clone();
                    let mut offset = marker.content_start_offset;
                    for span in stripped_spans.iter_mut() {
                        if offset == 0 {
                            break;
                        }
                        let cut = offset.min(span.text.len());
                        if !span.text.is_char_boundary(cut) {
                            break;
                        }
                        span.text = span.text[cut..].to_string();
                        offset -= cut;
                    }

                    let inlines = build_inlines_from_spans(&stripped_spans, &page.links);
                    list_items.push(ListItem { indent_level: indent, inlines });
                    j += 1;
                } else if !list_items.is_empty()
                    && curr_line.bbox.x0 > base_x0 + 3.0
                    && gap > 0.0
                    && gap <= pitch * 1.6
                    && try_detect_table(&page_lines[j..]).is_none()
                    && !(allow_code && try_detect_code_block(&page_lines[j..]).is_some())
                {
                    let inlines = build_inlines_from_spans(&curr_line.spans, &page.links);
                    if let Some(last_item) = list_items.last_mut() {
                        last_item.inlines = merge_inlines_with_dehyphenation(std::mem::take(&mut last_item.inlines), inlines);
                    }
                    j += 1;
                } else {
                    break;
                }
            }

            tagged.push((Block::List { ordered: is_ordered, items: list_items }, false));
            paragraph_lines = 0;
            i = j;
            continue;
        }

        // 4. Heading candidate
        if let Some(level) = classify_heading(line, body_size, heading_clusters) {
            let plain: Vec<_> = line
                .spans
                .iter()
                .cloned()
                .map(|mut s| {
                    s.is_bold = false;
                    s
                })
                .collect();
            let inlines = build_inlines_from_spans(&plain, &page.links);
            // A heading that wraps onto a second line stays one heading.
            let wraps = i > 0 && {
                let prev = &page_lines[i - 1];
                let gap = line.bbox.y1 - prev.bbox.y1;
                gap > 0.0 && gap <= line.bbox.height() * 1.6 && (prev.bbox.height() - line.bbox.height()).abs() < 1.0
            };
            if let (true, Some((Block::Heading { level: prev_level, inlines: prev_inlines }, _))) = (wraps, tagged.last_mut()) {
                if *prev_level == level {
                    *prev_inlines = merge_inlines_with_dehyphenation(std::mem::take(prev_inlines), inlines);
                    i += 1;
                    continue;
                }
            }
            tagged.push((Block::Heading { level, inlines }, false));
            paragraph_lines = 0;
            i += 1;
            continue;
        }

        // 5. Paragraph line: decide whether it continues the paragraph above
        let continues = paragraph_lines > 0 && i > 0 && {
            let prev = &page_lines[i - 1];
            let gap = line.bbox.y1 - prev.bbox.y1;
            let shift = line.bbox.x0 - prev.bbox.x0;
            let same_block = gap > 0.0 && gap <= pitch * 1.35;
            // The first line of a paragraph may be indented; later lines must stay aligned.
            let aligned = if paragraph_lines == 1 { shift <= 8.0 && shift >= -40.0 } else { shift.abs() <= 8.0 };
            same_block && aligned
        };
        paragraph_lines = if continues { paragraph_lines + 1 } else { 1 };
        let inlines = build_inlines_from_spans(&line.spans, &page.links);
        tagged.push((Block::Paragraph { inlines }, continues));
        i += 1;
    }

    let mut consolidated_blocks: Vec<Block> = Vec::new();
    for (block, continues) in tagged {
        if let (true, Block::Paragraph { inlines: next_inlines }) = (continues, &block) {
            if let Some(Block::Paragraph { inlines: prev_inlines }) = consolidated_blocks.last_mut() {
                let merged = merge_inlines_with_dehyphenation(std::mem::take(prev_inlines), next_inlines.clone());
                *prev_inlines = merged;
                continue;
            }
        }
        consolidated_blocks.push(block);
    }

    (consolidated_blocks, footnotes)
}

/// Most common baseline distance between consecutive lines of running text.
fn typical_line_pitch(lines: &[crate::heuristics::columns::TextLine], body_size: f64) -> f64 {
    let mut deltas: Vec<f64> = lines
        .windows(2)
        .map(|w| w[1].bbox.y1 - w[0].bbox.y1)
        .filter(|d| *d > body_size * 0.7 && *d < body_size * 2.2)
        .collect();
    if deltas.is_empty() {
        return body_size * 1.2;
    }
    deltas.sort_by(|a, b| a.total_cmp(b));
    // Lower quartile: paragraph gaps are larger than the line pitch, never smaller.
    deltas[deltas.len() / 4]
}

fn merge_cross_page_blocks(blocks: Vec<Block>) -> Vec<Block> {
    if blocks.len() <= 1 {
        return blocks;
    }

    let mut result: Vec<Block> = Vec::with_capacity(blocks.len());

    for block in blocks {
        if let Block::Paragraph { inlines: next_inlines } = &block {
            if let Some(Block::Paragraph { inlines: prev_inlines }) = result.last_mut() {
                let prev_text = crate::model::inlines_to_plain_text(prev_inlines);
                let next_text = crate::model::inlines_to_plain_text(next_inlines);

                if can_join_cross_page_paragraphs(&prev_text, &next_text) {
                    let merged = merge_inlines_with_dehyphenation(prev_inlines.clone(), next_inlines.clone());
                    *prev_inlines = merged;
                    continue;
                }
            }
        }
        result.push(block);
    }

    result
}

/// MediaBox origin and size; the box may be inherited from a parent Pages node.
fn get_page_dimensions(doc: &Document, page_dict: &lopdf::Dictionary) -> ((f64, f64), f64, f64) {
    let mut node = Some(page_dict);
    for _ in 0..16 {
        let Some(dict) = node else { break };
        let media_box = dict.get(b"MediaBox").ok().and_then(|o| match o {
            Object::Reference(id) => doc.get_object(*id).ok(),
            other => Some(other),
        });
        if let Some(Object::Array(arr)) = media_box {
            if let (Some(x0), Some(y0), Some(x1), Some(y1)) = (
                get_num(arr.get(0)),
                get_num(arr.get(1)),
                get_num(arr.get(2)),
                get_num(arr.get(3)),
            ) {
                return ((x0.min(x1), y0.min(y1)), (x1 - x0).abs(), (y1 - y0).abs());
            }
        }
        node = dict.get(b"Parent").ok().and_then(|o| resolve_dict(o, doc));
    }
    ((0.0, 0.0), 595.32, 841.92)
}

fn resolve_dict<'a>(obj: &'a Object, doc: &'a Document) -> Option<&'a lopdf::Dictionary> {
    match obj {
        Object::Dictionary(d) => Some(d),
        Object::Reference(id) => doc.get_object(*id).and_then(Object::as_dict).ok(),
        _ => None,
    }
}

fn get_num(obj: Option<&Object>) -> Option<f64> {
    match obj {
        Some(Object::Integer(i)) => Some(*i as f64),
        Some(Object::Real(f)) => Some(*f as f64),
        _ => None,
    }
}
