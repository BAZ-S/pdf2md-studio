use std::collections::HashMap;

use lopdf::content::Content;
use lopdf::{Dictionary, Document, Object, ObjectId};
use unicode_normalization::UnicodeNormalization;

use crate::fonts::FontInfo;
use crate::raw::{Rect, TextSpan};

type Matrix = [f64; 6];

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
const MAX_FORM_DEPTH: usize = 8;

#[derive(Clone)]
struct GraphicsState {
    ctm: Matrix,
    font: Vec<u8>,
    font_size: f64,
    char_spacing: f64,
    word_spacing: f64,
    h_scale: f64,
    leading: f64,
    rise: f64,
}

struct OpenSpan {
    text: String,
    x0: f64,
    x1: f64,
    baseline: f64,
    size: f64,
    font: usize,
    pending_space: bool,
    glyphs: usize,
    last_origin: f64,
    last_step: Option<f64>,
    /// Offset of a gap blank inserted right before the previous glyph.
    fresh_space: Option<usize>,
    /// Byte offset and width of every blank that was inferred from a gap between glyphs.
    gap_spaces: Vec<(usize, f64)>,
}

struct Extractor<'a> {
    doc: &'a Document,
    page_height: f64,
    origin: (f64, f64),
    fonts: Vec<FontInfo>,
    font_ids: HashMap<usize, usize>,
    spans: Vec<TextSpan>,
    open: Option<OpenSpan>,
    carry_space: bool,
}

/// Extracts positioned text spans from a page, following the PDF text model
/// (text state, glyph widths, font encodings, nested form XObjects).
pub fn extract_page_spans(doc: &Document, page_id: ObjectId, page_height: f64, origin: (f64, f64)) -> Vec<TextSpan> {
    let mut extractor = Extractor {
        doc,
        page_height,
        origin,
        fonts: vec![FontInfo::fallback()],
        font_ids: HashMap::new(),
        spans: Vec::new(),
        open: None,
        carry_space: false,
    };

    let resources = page_resources(doc, page_id);
    {
        let data = doc.get_page_content(page_id);
        if let Ok(content) = Content::decode(&data) {
            let state = GraphicsState {
                ctm: IDENTITY,
                font: Vec::new(),
                font_size: 0.0,
                char_spacing: 0.0,
                word_spacing: 0.0,
                h_scale: 1.0,
                leading: 0.0,
                rise: 0.0,
            };
            extractor.run(&content, &resources, state, 0);
        }
    }
    extractor.flush();
    extractor.spans
}

/// Page resources, nearest first (own dictionary, then inherited ones).
fn page_resources(doc: &Document, page_id: ObjectId) -> Vec<&Dictionary> {
    let mut result = Vec::new();
    if let Ok((own, inherited)) = doc.get_page_resources(page_id) {
        if let Some(dict) = own {
            result.push(dict);
        }
        for id in inherited {
            if let Ok(dict) = doc.get_dictionary(id) {
                result.push(dict);
            }
        }
    }
    result
}

fn deref<'a>(doc: &'a Document, obj: &'a Object) -> Option<&'a Object> {
    match obj {
        Object::Reference(id) => doc.get_object(*id).ok(),
        other => Some(other),
    }
}

fn num(obj: Option<&Object>) -> Option<f64> {
    match obj {
        Some(Object::Integer(i)) => Some(*i as f64),
        Some(Object::Real(f)) => Some(*f as f64),
        _ => None,
    }
}

fn matrix_from(operands: &[Object]) -> Option<Matrix> {
    let mut m = [0.0; 6];
    for (i, slot) in m.iter_mut().enumerate() {
        *slot = num(operands.get(i))?;
    }
    Some(m)
}

/// `a` applied first, then `b`.
fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
        a[4] * b[0] + a[5] * b[2] + b[4],
        a[4] * b[1] + a[5] * b[3] + b[5],
    ]
}

impl<'a> Extractor<'a> {
    fn lookup_resource(&self, resources: &[&'a Dictionary], category: &[u8], name: &[u8]) -> Option<&'a Object> {
        for res in resources {
            let Some(Object::Dictionary(dict)) = res.get(category).ok().and_then(|o| deref(self.doc, o)) else {
                continue;
            };
            if let Ok(obj) = dict.get(name) {
                return deref(self.doc, obj);
            }
        }
        None
    }

    fn font_index(&mut self, resources: &[&'a Dictionary], name: &[u8]) -> usize {
        let Some(Object::Dictionary(dict)) = self.lookup_resource(resources, b"Font", name) else {
            return 0;
        };
        let key = dict as *const Dictionary as usize;
        if let Some(&idx) = self.font_ids.get(&key) {
            return idx;
        }
        self.fonts.push(FontInfo::from_dict(dict, self.doc));
        let idx = self.fonts.len() - 1;
        self.font_ids.insert(key, idx);
        idx
    }

    fn run(&mut self, content: &Content, resources: &[&'a Dictionary], initial: GraphicsState, depth: usize) {
        let mut gs = initial;
        let mut stack: Vec<GraphicsState> = Vec::new();
        let mut tm = IDENTITY;
        let mut tlm = IDENTITY;
        let mut font_idx = self.font_index(resources, &gs.font.clone());

        for op in &content.operations {
            let args = &op.operands;
            match op.operator.as_str() {
                "q" => stack.push(gs.clone()),
                "Q" => {
                    if let Some(prev) = stack.pop() {
                        gs = prev;
                        font_idx = self.font_index(resources, &gs.font.clone());
                    }
                }
                "cm" => {
                    if let Some(m) = matrix_from(args) {
                        gs.ctm = multiply(&m, &gs.ctm);
                    }
                }
                "BT" => {
                    tm = IDENTITY;
                    tlm = IDENTITY;
                }
                "Tf" => {
                    if let Some(Object::Name(name)) = args.first() {
                        gs.font = name.clone();
                        font_idx = self.font_index(resources, name);
                    }
                    if let Some(size) = num(args.get(1)) {
                        gs.font_size = size;
                    }
                }
                "Tc" => gs.char_spacing = num(args.first()).unwrap_or(0.0),
                "Tw" => gs.word_spacing = num(args.first()).unwrap_or(0.0),
                "Tz" => gs.h_scale = num(args.first()).unwrap_or(100.0) / 100.0,
                "TL" => gs.leading = num(args.first()).unwrap_or(0.0),
                "Ts" => gs.rise = num(args.first()).unwrap_or(0.0),
                "Tm" => {
                    if let Some(m) = matrix_from(args) {
                        tm = m;
                        tlm = m;
                    }
                }
                "Td" | "TD" => {
                    if let (Some(tx), Some(ty)) = (num(args.first()), num(args.get(1))) {
                        if op.operator == "TD" {
                            gs.leading = -ty;
                        }
                        tlm = multiply(&[1.0, 0.0, 0.0, 1.0, tx, ty], &tlm);
                        tm = tlm;
                    }
                }
                "T*" => {
                    tlm = multiply(&[1.0, 0.0, 0.0, 1.0, 0.0, -gs.leading], &tlm);
                    tm = tlm;
                }
                "Tj" => {
                    if let Some(Object::String(bytes, _)) = args.first() {
                        self.show(bytes, &gs, font_idx, &mut tm);
                    }
                }
                "'" | "\"" => {
                    let text = if op.operator == "\"" {
                        gs.word_spacing = num(args.first()).unwrap_or(gs.word_spacing);
                        gs.char_spacing = num(args.get(1)).unwrap_or(gs.char_spacing);
                        args.get(2)
                    } else {
                        args.first()
                    };
                    tlm = multiply(&[1.0, 0.0, 0.0, 1.0, 0.0, -gs.leading], &tlm);
                    tm = tlm;
                    if let Some(Object::String(bytes, _)) = text {
                        self.show(bytes, &gs, font_idx, &mut tm);
                    }
                }
                "TJ" => {
                    if let Some(Object::Array(items)) = args.first() {
                        for item in items {
                            match item {
                                Object::String(bytes, _) => self.show(bytes, &gs, font_idx, &mut tm),
                                other => {
                                    if let Some(adjust) = num(Some(other)) {
                                        let tx = -adjust / 1000.0 * gs.font_size * gs.h_scale;
                                        tm = multiply(&[1.0, 0.0, 0.0, 1.0, tx, 0.0], &tm);
                                    }
                                }
                            }
                        }
                    }
                }
                "Do" => {
                    if depth < MAX_FORM_DEPTH {
                        if let Some(Object::Name(name)) = args.first() {
                            self.run_form(resources, name, &gs, depth);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn run_form(&mut self, resources: &[&'a Dictionary], name: &[u8], gs: &GraphicsState, depth: usize) {
        let Some(Object::Stream(stream)) = self.lookup_resource(resources, b"XObject", name) else { return };
        let is_form = stream.dict.get(b"Subtype").ok().and_then(|o| o.as_name().ok()) == Some(b"Form".as_slice());
        if !is_form {
            return;
        }
        let Ok(data) = stream.decompressed_content().or_else(|_| stream.get_plain_content()) else { return };
        let Ok(content) = Content::decode(&data) else { return };

        let mut state = gs.clone();
        if let Some(Object::Array(m)) = stream.dict.get(b"Matrix").ok().and_then(|o| deref(self.doc, o)) {
            if let Some(m) = matrix_from(m) {
                state.ctm = multiply(&m, &state.ctm);
            }
        }

        let mut form_resources: Vec<&'a Dictionary> = Vec::new();
        if let Some(Object::Dictionary(dict)) = stream.dict.get(b"Resources").ok().and_then(|o| deref(self.doc, o)) {
            form_resources.push(dict);
        }
        form_resources.extend_from_slice(resources);
        self.run(&content, &form_resources, state, depth + 1);
    }

    fn show(&mut self, bytes: &[u8], gs: &GraphicsState, font_idx: usize, tm: &mut Matrix) {
        let glyphs = self.fonts[font_idx].decode(bytes);
        for glyph in glyphs {
            let trm = multiply(tm, &gs.ctm);
            let size = gs.font_size * self.fonts[font_idx].size_scale * (trm[2] * trm[2] + trm[3] * trm[3]).sqrt();
            let h_size = gs.font_size * gs.h_scale * (trm[0] * trm[0] + trm[1] * trm[1]).sqrt();
            let x = trm[4] + gs.rise * trm[2] - self.origin.0;
            let y = trm[5] + gs.rise * trm[3] - self.origin.1;
            let advance_em = glyph.width / 1000.0;
            let spacing = gs.char_spacing + if glyph.is_space_code { gs.word_spacing } else { 0.0 };
            let tx = (advance_em * gs.font_size + spacing) * gs.h_scale;

            // Upright text only; rotated glyphs would scramble the line structure.
            let upright = trm[0] > 0.0 && trm[1].abs() <= trm[0].abs() * 0.3;
            if upright && size > 0.5 {
                self.push_glyph(&glyph.text, x, y, advance_em * h_size, size, font_idx);
            }
            *tm = multiply(&[1.0, 0.0, 0.0, 1.0, tx, 0.0], tm);
        }
    }

    fn push_glyph(&mut self, text: &str, x: f64, y: f64, width: f64, size: f64, font: usize) {
        let baseline = self.page_height - y;
        let is_blank = text.is_empty() || text.chars().all(|c| c.is_whitespace() || c == '\u{a0}');

        let same_face = self.open.as_ref().map_or(false, |o| o.font == font || self.fonts[o.font].same_face(&self.fonts[font]));
        if let Some(open) = self.open.as_mut() {
            let gap = x - open.x1;
            let same_run = same_face
                && (open.size - size).abs() < 0.3
                && (open.baseline - baseline).abs() < size * 0.1
                && gap > -size * 1.0
                && gap < size * 0.8;
            if same_run {
                if is_blank {
                    open.pending_space |= !text.is_empty();
                } else {
                    // Fixed-pitch layouts (listings set on a character grid) advance by the same
                    // step for every glyph; the slack around narrow letters is not a word gap.
                    let step = x - open.last_origin;
                    let on_grid = open.last_step.map_or(false, |prev| (step - prev).abs() < size * 0.004) && step < size * 0.75;
                    if on_grid && !open.pending_space {
                        if let Some(offset) = open.fresh_space.take() {
                            if open.text.as_bytes().get(offset) == Some(&b' ') {
                                open.text.remove(offset);
                                open.gap_spaces.pop();
                            }
                        }
                    } else if (open.pending_space || gap > size * 0.13) && !open.text.ends_with(' ') {
                        open.fresh_space = None;
                        if !open.pending_space {
                            open.gap_spaces.push((open.text.len(), gap));
                            open.fresh_space = Some(open.text.len());
                        }
                        open.text.push(' ');
                    } else {
                        open.fresh_space = None;
                    }
                    open.last_step = (!open.pending_space && step > 0.0).then_some(step);
                    open.last_origin = x;
                    open.pending_space = false;
                    open.glyphs += 1;
                    open.text.push_str(text);
                    open.x1 = open.x1.max(x + width);
                }
                return;
            }
        }

        self.flush();
        if is_blank {
            // A blank between two runs (e.g. before a font change) still separates words.
            self.carry_space |= !text.is_empty();
            return;
        }
        let mut content = String::new();
        if std::mem::take(&mut self.carry_space) {
            content.push(' ');
        }
        content.push_str(text);
        self.open = Some(OpenSpan {
            text: content,
            x0: x,
            x1: x + width,
            baseline,
            size,
            font,
            pending_space: false,
            glyphs: 1,
            last_origin: x,
            last_step: None,
            fresh_space: None,
            gap_spaces: Vec::new(),
        });
    }

    fn flush(&mut self) {
        let Some(mut open) = self.open.take() else { return };
        remove_letter_spacing(&mut open);
        let font = &self.fonts[open.font];
        let mut text = clean_text(&open.text, font.compose_accents);
        if text.trim().is_empty() {
            return;
        }
        if open.pending_space {
            text.push(' ');
        }
        self.spans.push(TextSpan {
            text,
            bbox: Rect::new(open.x0, open.baseline - open.size, open.x1, open.baseline),
            font_name: font.name.clone(),
            font_size: (open.size * 100.0).round() / 100.0,
            is_bold: font.is_bold,
            is_italic: font.is_italic,
            is_monospace: font.is_monospace,
        });
    }
}

/// Letter-spaced text (tracking) has a gap after almost every glyph. Only the clearly
/// wider gaps are word boundaries; the regular ones are removed again.
fn remove_letter_spacing(open: &mut OpenSpan) {
    let mut widths: Vec<f64> = open.gap_spaces.iter().map(|(_, w)| *w).collect();
    widths.sort_by(|a, b| a.total_cmp(b));

    let limit = if widths.len() >= 3 && widths.len() * 5 >= open.glyphs.saturating_sub(1) * 3 {
        // Nearly every glyph is followed by a gap: uniform tracking.
        widths[widths.len() / 2] + open.size * 0.2
    } else if widths.len() >= 4 {
        // Listings set on a character grid: narrow gaps inside the words, whole empty cells
        // between them. Two clearly separated groups of gap widths give this away.
        let split = (1..widths.len())
            .filter(|&i| widths[i] >= widths[i - 1] * 1.8 && widths[i] >= open.size * 0.5 && widths[i - 1] < open.size * 0.42)
            .last();
        match split {
            Some(i) if i >= 2 => (widths[i - 1] + widths[i]) / 2.0,
            _ => return,
        }
    } else {
        return;
    };

    for (offset, width) in open.gap_spaces.iter().rev() {
        if *width < limit && open.text.as_bytes().get(*offset) == Some(&b' ') {
            open.text.remove(*offset);
        }
    }
    open.gap_spaces.clear();
}

fn combining_mark(accent: char) -> Option<char> {
    Some(match accent {
        '¨' => '\u{308}',
        '´' => '\u{301}',
        '`' => '\u{300}',
        'ˆ' => '\u{302}',
        '˜' => '\u{303}',
        'ˇ' => '\u{30c}',
        '˘' => '\u{306}',
        '¯' => '\u{304}',
        '˚' => '\u{30a}',
        '˙' => '\u{307}',
        _ => return None,
    })
}

/// Expands presentation ligatures (ﬁ → fi), drops control characters and, for classic TeX
/// fonts, joins a free-standing accent with the letter that follows it (¨u → ü).
fn clean_text(text: &str, compose_accents: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{fb00}'..='\u{fb06}' => out.extend(c.to_string().nfkc()),
            '\u{a0}' => out.push(' '),
            c if c.is_control() => {}
            c => {
                if compose_accents {
                    if let (Some(mark), Some(next)) = (combining_mark(c), chars.peek().copied()) {
                        if next.is_alphabetic() {
                            let base = match next {
                                'ı' => 'i',
                                'ȷ' => 'j',
                                other => other,
                            };
                            chars.next();
                            out.extend([base, mark].iter().collect::<String>().nfc());
                            continue;
                        }
                    }
                }
                out.push(c);
            }
        }
    }
    out
}
