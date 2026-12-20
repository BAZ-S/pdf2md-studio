use std::collections::HashMap;

use lopdf::{Dictionary, Document, Object};

use crate::glyph_names::{GLYPH_NAMES, MAC_ROMAN, STANDARD, WIN_ANSI};

/// One decoded character code: its Unicode text and advance width in text space units (1/1000 em).
pub struct Glyph {
    pub text: String,
    pub width: f64,
    pub is_space_code: bool,
}

/// Everything needed to turn the bytes of a text-showing operator into Unicode with widths.
pub struct FontInfo {
    pub name: String,
    pub is_bold: bool,
    pub is_italic: bool,
    pub is_monospace: bool,
    pub is_math: bool,
    /// TeX font without ToUnicode: accents are separate glyphs placed before the letter.
    pub compose_accents: bool,
    /// Type3 fonts: factor from the nominal Tf size to the real glyph size.
    pub size_scale: f64,
    two_byte: bool,
    to_unicode: HashMap<u32, String>,
    simple: Vec<Option<String>>,
    widths: HashMap<u32, f64>,
    default_width: f64,
}

impl FontInfo {
    pub fn fallback() -> Self {
        let simple = (0..256usize).map(|c| table_char(&WIN_ANSI, c)).collect();
        FontInfo {
            name: "Unknown".to_string(),
            is_bold: false,
            is_italic: false,
            is_monospace: false,
            is_math: false,
            compose_accents: false,
            size_scale: 1.0,
            two_byte: false,
            to_unicode: HashMap::new(),
            simple,
            widths: HashMap::new(),
            default_width: 500.0,
        }
    }

    pub fn from_dict(font: &Dictionary, doc: &Document) -> Self {
        let base_font = font
            .get(b"BaseFont")
            .ok()
            .and_then(|o| o.as_name().ok())
            .map(|n| String::from_utf8_lossy(n).to_string())
            .unwrap_or_default();
        // Strip the subset prefix ("ABCDEF+").
        let name = match base_font.split_once('+') {
            Some((prefix, rest)) if prefix.len() == 6 => rest.to_string(),
            _ => base_font,
        };
        let subtype = font.get(b"Subtype").ok().and_then(|o| o.as_name().ok()).unwrap_or(b"");

        let descriptor_owner = if subtype == b"Type0" { descendant_font(font, doc) } else { Some(font) };
        let descriptor = descriptor_owner.and_then(|f| deref_dict(f.get(b"FontDescriptor").ok(), doc));
        let flags = descriptor.and_then(|d| d.get(b"Flags").ok()).and_then(|o| o.as_i64().ok()).unwrap_or(0);

        let lower = name.to_lowercase();
        let tex = tex_family(&lower);
        let is_bold = lower.contains("bold")
            || lower.contains("heavy")
            || lower.contains("black")
            || lower.contains("semibold")
            || matches!(tex, Some(f) if f.starts_with("cmbx") || f.starts_with("sfbx") || f.starts_with("ecbx")
                || f.starts_with("cmssbx") || f.starts_with("sfsx") || f.starts_with("cmb") && !f.starts_with("cmbsy"))
            || descriptor
                .and_then(|d| d.get(b"FontWeight").ok())
                .and_then(num)
                .map_or(false, |w| w >= 600.0);
        let is_italic = lower.contains("italic")
            || lower.contains("oblique")
            || matches!(tex, Some(f) if f.starts_with("cmti") || f.starts_with("sfti") || f.starts_with("cmsl")
                || f.starts_with("sfsl") || f.starts_with("cmbxti") || f.starts_with("sfbi") || f.starts_with("cmssi")
                || f.starts_with("sfsi"));
        let is_monospace = lower.contains("mono")
            || lower.contains("courier")
            || lower.contains("consolas")
            || lower.contains("menlo")
            || lower.contains("typewriter")
            || matches!(tex, Some(f) if f.starts_with("cmtt") || f.starts_with("sftt") || f.starts_with("ectt")
                || f.starts_with("cmitt") || f.starts_with("cmsltt") || f.starts_with("lmtt"))
            || (flags & 1 != 0 && tex.is_none() && !lower.is_empty() && lower.contains("tt"));
        let is_math = matches!(tex, Some(f) if f.starts_with("cmmi") || f.starts_with("cmsy") || f.starts_with("cmex")
            || f.starts_with("msam") || f.starts_with("msbm") || f.starts_with("cmbsy") || f.starts_with("cmmib")
            || f.starts_with("eufm") || f.starts_with("lmmi") || f.starts_with("lmsy") || f.starts_with("rsfs"))
            || lower.contains("math");

        let to_unicode = font
            .get(b"ToUnicode")
            .ok()
            .and_then(|o| deref(o, doc))
            .and_then(|o| o.as_stream().ok())
            .and_then(|s| s.decompressed_content().ok().or_else(|| Some(s.content.clone())))
            .map(|data| parse_to_unicode(&data))
            .unwrap_or_default();

        let mut info = FontInfo {
            name,
            is_bold,
            is_italic,
            is_monospace,
            is_math,
            compose_accents: tex.is_some(),
            size_scale: 1.0,
            two_byte: subtype == b"Type0",
            to_unicode,
            simple: Vec::new(),
            widths: HashMap::new(),
            default_width: if is_monospace { 600.0 } else { 500.0 },
        };

        if info.two_byte {
            if let Some(desc_font) = descendant_font(font, doc) {
                info.default_width = desc_font.get(b"DW").ok().and_then(num).unwrap_or(1000.0);
                if let Some(Object::Array(w)) = desc_font.get(b"W").ok().and_then(|o| deref(o, doc)) {
                    parse_cid_widths(w, doc, &mut info.widths);
                }
            }
        } else {
            info.simple = build_simple_encoding(font, subtype, descriptor, &lower, doc);
            let mut scale = 1.0;
            if subtype == b"Type3" {
                // Type3 widths are in glyph space; FontMatrix maps them to text space.
                if let Some(Object::Array(m)) = font.get(b"FontMatrix").ok().and_then(|o| deref(o, doc)) {
                    scale = m.first().and_then(num).unwrap_or(0.001).abs() * 1000.0;
                    let vertical = m.get(3).and_then(num).unwrap_or(0.001).abs() * 1000.0;
                    if vertical > 0.0 {
                        info.size_scale = vertical;
                    }
                }
            }
            if let Some(missing) = descriptor.and_then(|d| d.get(b"MissingWidth").ok()).and_then(num) {
                if missing > 0.0 {
                    info.default_width = missing;
                }
            }
            let first = font.get(b"FirstChar").ok().and_then(num).unwrap_or(0.0) as u32;
            if let Some(Object::Array(widths)) = font.get(b"Widths").ok().and_then(|o| deref(o, doc)) {
                for (i, w) in widths.iter().enumerate() {
                    if let Some(w) = deref(w, doc).and_then(num) {
                        info.widths.insert(first + i as u32, w * scale);
                    }
                }
            }
        }

        info
    }

    /// Fonts split into several subsets still belong to the same run of text.
    pub fn same_face(&self, other: &FontInfo) -> bool {
        self.name == other.name
            && self.is_bold == other.is_bold
            && self.is_italic == other.is_italic
            && self.is_monospace == other.is_monospace
    }

    pub fn decode(&self, bytes: &[u8]) -> Vec<Glyph> {
        let mut glyphs = Vec::with_capacity(bytes.len());
        if self.two_byte {
            for pair in bytes.chunks(2) {
                let code = if pair.len() == 2 { (pair[0] as u32) << 8 | pair[1] as u32 } else { pair[0] as u32 };
                let text = self.to_unicode.get(&code).cloned().unwrap_or_default();
                let width = self.widths.get(&code).copied().unwrap_or(self.default_width);
                glyphs.push(Glyph { text, width, is_space_code: false });
            }
        } else {
            for &b in bytes {
                let code = b as u32;
                let text = match self.to_unicode.get(&code) {
                    Some(t) if !t.is_empty() && !t.contains('\u{0}') => t.clone(),
                    _ => self.simple.get(b as usize).cloned().flatten().unwrap_or_default(),
                };
                let width = self.widths.get(&code).copied().unwrap_or(self.default_width);
                glyphs.push(Glyph { text, width, is_space_code: b == 32 });
            }
        }
        glyphs
    }
}

/// "cmr10", "sfbx1200" … for TeX fonts (name without the trailing design size), otherwise None.
fn tex_family(lower: &str) -> Option<&str> {
    let family = lower.trim_end_matches(|c: char| c.is_ascii_digit());
    let known = ["cm", "sf", "ec", "lm", "ms", "eu", "rsfs", "tc"];
    if family.len() < lower.len() && known.iter().any(|p| family.starts_with(p)) && family.len() <= 8 {
        Some(family)
    } else {
        None
    }
}

fn deref<'a>(obj: &'a Object, doc: &'a Document) -> Option<&'a Object> {
    match obj {
        Object::Reference(id) => doc.get_object(*id).ok(),
        other => Some(other),
    }
}

fn deref_dict<'a>(obj: Option<&'a Object>, doc: &'a Document) -> Option<&'a Dictionary> {
    match deref(obj?, doc)? {
        Object::Dictionary(d) => Some(d),
        Object::Stream(s) => Some(&s.dict),
        _ => None,
    }
}

fn num(obj: &Object) -> Option<f64> {
    match obj {
        Object::Integer(i) => Some(*i as f64),
        Object::Real(f) => Some(*f as f64),
        _ => None,
    }
}

fn descendant_font<'a>(font: &'a Dictionary, doc: &'a Document) -> Option<&'a Dictionary> {
    match deref(font.get(b"DescendantFonts").ok()?, doc)? {
        Object::Array(arr) => deref_dict(arr.first(), doc),
        _ => None,
    }
}

fn parse_cid_widths(w: &[Object], doc: &Document, out: &mut HashMap<u32, f64>) {
    let mut i = 0;
    while i < w.len() {
        let Some(first) = deref(&w[i], doc).and_then(num) else { break };
        let first = first as u32;
        match w.get(i + 1).and_then(|o| deref(o, doc)) {
            Some(Object::Array(list)) => {
                for (k, width) in list.iter().enumerate() {
                    if let Some(width) = deref(width, doc).and_then(num) {
                        out.insert(first + k as u32, width);
                    }
                }
                i += 2;
            }
            Some(last) => {
                let (Some(last), Some(width)) = (num(last), w.get(i + 2).and_then(|o| deref(o, doc)).and_then(num))
                else {
                    break;
                };
                let last = (last as u32).min(first.saturating_add(65535));
                for cid in first..=last {
                    out.insert(cid, width);
                }
                i += 3;
            }
            None => break,
        }
    }
}

fn table_char(table: &[char; 256], code: usize) -> Option<String> {
    match table[code] {
        '\u{0}' => None,
        c => Some(c.to_string()),
    }
}

fn build_simple_encoding(
    font: &Dictionary,
    subtype: &[u8],
    descriptor: Option<&Dictionary>,
    lower_name: &str,
    doc: &Document,
) -> Vec<Option<String>> {
    let named = |name: &[u8]| -> Option<&'static [char; 256]> {
        match name {
            b"WinAnsiEncoding" => Some(&WIN_ANSI),
            b"MacRomanEncoding" => Some(&MAC_ROMAN),
            b"StandardEncoding" => Some(&STANDARD),
            _ => None,
        }
    };

    let encoding = font.get(b"Encoding").ok().and_then(|o| deref(o, doc));
    let mut base: Option<&'static [char; 256]> = None;
    let mut differences: Option<&Vec<Object>> = None;
    match encoding {
        Some(Object::Name(n)) => base = named(n),
        Some(Object::Dictionary(d)) => {
            base = d.get(b"BaseEncoding").ok().and_then(|o| o.as_name().ok()).and_then(named);
            if let Some(Object::Array(diff)) = d.get(b"Differences").ok().and_then(|o| deref(o, doc)) {
                differences = Some(diff);
            }
        }
        _ => {}
    }

    let mut map: Vec<Option<String>> = match base {
        Some(table) => (0..256).map(|c| table_char(table, c)).collect(),
        None => {
            // No explicit base: use the encoding built into the embedded font program, if any.
            let builtin = descriptor
                .and_then(|d| d.get(b"FontFile").ok())
                .and_then(|o| deref(o, doc))
                .and_then(|o| o.as_stream().ok())
                .and_then(|s| s.decompressed_content().ok().or_else(|| Some(s.content.clone())))
                .and_then(|data| parse_type1_encoding(&data));
            match builtin {
                Some(map) => map,
                None => match tex_builtin_encoding(lower_name) {
                    Some(map) => map,
                    None => {
                        let table = if subtype == b"TrueType" { &WIN_ANSI } else { &STANDARD };
                        (0..256).map(|c| table_char(table, c)).collect()
                    }
                },
            }
        }
    };

    if let Some(diff) = differences {
        let mut code = 0usize;
        for item in diff {
            match deref(item, doc) {
                Some(Object::Integer(i)) => code = (*i).max(0) as usize,
                Some(Object::Name(n)) => {
                    if code < 256 {
                        let name = String::from_utf8_lossy(n);
                        if let Some(text) = glyph_name_to_unicode(&name) {
                            map[code] = Some(text);
                        } else if name != ".notdef" && map[code].is_none() {
                            map[code] = None;
                        }
                    }
                    code += 1;
                }
                _ => {}
            }
        }
    }

    map
}

/// Reads `dup 65 /A put` entries from the clear-text header of an embedded Type1 font.
fn parse_type1_encoding(data: &[u8]) -> Option<Vec<Option<String>>> {
    let pos = find(data, b"/Encoding")?;
    let end = find(&data[pos..], b"eexec").map_or(data.len(), |e| pos + e);
    let text = String::from_utf8_lossy(&data[pos..end.min(pos + 20000)]);
    let head: String = text.chars().take(40).collect();
    if head.contains("StandardEncoding") {
        return Some((0..256).map(|c| table_char(&STANDARD, c)).collect());
    }

    let mut map: Vec<Option<String>> = vec![None; 256];
    let mut found = false;
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let mut i = 0;
    while i + 2 < tokens.len() {
        if tokens[i] == "dup" {
            if let (Ok(code), Some(name)) = (tokens[i + 1].parse::<usize>(), tokens[i + 2].strip_prefix('/')) {
                if code < 256 {
                    map[code] = glyph_name_to_unicode(name);
                    found = true;
                }
                i += 3;
                continue;
            }
            // "dup 65/A put" without a space
            if let Some((code, name)) = tokens[i + 1].split_once('/') {
                if let Ok(code) = code.parse::<usize>() {
                    if code < 256 {
                        map[code] = glyph_name_to_unicode(name);
                        found = true;
                    }
                }
            }
        } else if tokens[i] == "def" && found {
            break;
        }
        i += 1;
    }
    found.then_some(map)
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Fallback for TeX text fonts whose program cannot be read (e.g. CFF): classic OT1 layout.
fn tex_builtin_encoding(lower_name: &str) -> Option<Vec<Option<String>>> {
    let family = tex_family(lower_name)?;
    let text_font = ["cmr", "cmbx", "cmti", "cmsl", "cmss", "cmtt", "cmcsc", "cmb"];
    if !text_font.iter().any(|p| family.starts_with(p)) || family.starts_with("cmbsy") {
        return None;
    }
    let mut map: Vec<Option<String>> = (0..256).map(|c| table_char(&STANDARD, c)).collect();
    let low = [
        "Γ", "Δ", "Θ", "Λ", "Ξ", "Π", "Σ", "Υ", "Φ", "Ψ", "Ω", "ff", "fi", "fl", "ffi", "ffl", "ı", "ȷ", "`", "´", "ˇ",
        "˘", "¯", "˚", "¸", "ß", "æ", "œ", "ø", "Æ", "Œ", "Ø",
    ];
    for (i, s) in low.iter().enumerate() {
        map[i] = Some(s.to_string());
    }
    for (code, s) in [(0x22, "”"), (0x27, "’"), (0x5C, "“"), (0x60, "‘"), (0x7B, "–"), (0x7C, "—"), (0x7F, "¨")] {
        map[code] = Some(s.to_string());
    }
    Some(map)
}

pub fn glyph_name_to_unicode(name: &str) -> Option<String> {
    if name.is_empty() || name == ".notdef" {
        return None;
    }
    if let Some(text) = lookup(name) {
        return Some(text.to_string());
    }
    // "uni20AC", "uni00660069", "u1F600"
    if let Some(hex) = name.strip_prefix("uni") {
        if hex.len() >= 4 && hex.len() % 4 == 0 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            let text: String = (0..hex.len() / 4)
                .filter_map(|i| u32::from_str_radix(&hex[i * 4..i * 4 + 4], 16).ok())
                .filter_map(char::from_u32)
                .collect();
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    if let Some(hex) = name.strip_prefix('u') {
        if (4..=6).contains(&hex.len()) && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            if let Some(c) = u32::from_str_radix(hex, 16).ok().and_then(char::from_u32) {
                return Some(c.to_string());
            }
        }
    }
    // "a.sc", "one.oldstyle"
    if let Some((base, _)) = name.split_once('.') {
        if !base.is_empty() {
            return glyph_name_to_unicode(base);
        }
    }
    // "f_f_i"
    if name.contains('_') {
        let parts: Vec<String> = name.split('_').filter_map(glyph_name_to_unicode).collect();
        if !parts.is_empty() {
            return Some(parts.concat());
        }
    }
    // TeX size variants: "parenleftbig", "summationdisplay", "radicalBigg" …
    for suffix in ["display", "text", "Bigg", "bigg", "Big", "big", "wide", "wider", "widest", "tp", "bt", "ex"] {
        if let Some(base) = name.strip_suffix(suffix) {
            if let Some(text) = lookup(base) {
                return Some(text.to_string());
            }
        }
    }
    None
}

fn lookup(name: &str) -> Option<&'static str> {
    GLYPH_NAMES
        .binary_search_by(|(n, _)| n.as_bytes().cmp(name.as_bytes()))
        .ok()
        .map(|i| GLYPH_NAMES[i].1)
}

fn utf16be_to_string(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes.chunks(2).map(|p| if p.len() == 2 { (p[0] as u16) << 8 | p[1] as u16 } else { p[0] as u16 }).collect();
    String::from_utf16_lossy(&units)
}

fn hex_bytes(hex: &str) -> Vec<u8> {
    let digits: Vec<u8> = hex.bytes().filter(|b| b.is_ascii_hexdigit()).collect();
    digits
        .chunks(2)
        .map(|p| {
            let s = if p.len() == 2 { [p[0], p[1]] } else { [p[0], b'0'] };
            u8::from_str_radix(std::str::from_utf8(&s).unwrap_or("0"), 16).unwrap_or(0)
        })
        .collect()
}

fn code_of(bytes: &[u8]) -> u32 {
    bytes.iter().take(4).fold(0u32, |acc, b| acc << 8 | *b as u32)
}

enum Token {
    Hex(Vec<u8>),
    Open,
    Close,
    Word(String),
}

fn tokenize_cmap(data: &[u8]) -> Vec<Token> {
    let text = String::from_utf8_lossy(data);
    let mut tokens = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        match c {
            '<' => {
                if matches!(chars.peek(), Some((_, '<'))) {
                    chars.next();
                    continue;
                }
                let mut hex = String::new();
                for (_, h) in chars.by_ref() {
                    if h == '>' {
                        break;
                    }
                    hex.push(h);
                }
                tokens.push(Token::Hex(hex_bytes(&hex)));
            }
            '[' => tokens.push(Token::Open),
            ']' => tokens.push(Token::Close),
            '%' => {
                for (_, h) in chars.by_ref() {
                    if h == '\n' || h == '\r' {
                        break;
                    }
                }
            }
            c if c.is_whitespace() || c == '>' => {}
            _ => {
                let mut end = start + c.len_utf8();
                while let Some(&(i, h)) = chars.peek() {
                    if h.is_whitespace() || matches!(h, '<' | '[' | ']' | '>') {
                        break;
                    }
                    end = i + h.len_utf8();
                    chars.next();
                }
                tokens.push(Token::Word(text[start..end].to_string()));
            }
        }
    }
    tokens
}

pub fn parse_to_unicode(data: &[u8]) -> HashMap<u32, String> {
    let tokens = tokenize_cmap(data);
    let mut map = HashMap::new();
    let mut i = 0;
    while i < tokens.len() {
        match &tokens[i] {
            Token::Word(w) if w == "beginbfchar" => {
                i += 1;
                while i + 1 < tokens.len() {
                    match (&tokens[i], &tokens[i + 1]) {
                        (Token::Hex(src), Token::Hex(dst)) => {
                            map.insert(code_of(src), utf16be_to_string(dst));
                            i += 2;
                        }
                        _ => break,
                    }
                }
            }
            Token::Word(w) if w == "beginbfrange" => {
                i += 1;
                while i + 2 < tokens.len() {
                    let (Token::Hex(lo), Token::Hex(hi)) = (&tokens[i], &tokens[i + 1]) else { break };
                    let (lo, hi) = (code_of(lo), code_of(hi).min(code_of(lo).saturating_add(65535)));
                    match &tokens[i + 2] {
                        Token::Hex(dst) => {
                            let base = utf16be_to_string(dst);
                            let mut chars: Vec<char> = base.chars().collect();
                            for (k, code) in (lo..=hi).enumerate() {
                                if let Some(last) = chars.last_mut() {
                                    let original = base.chars().last().unwrap_or(' ') as u32;
                                    if let Some(c) = char::from_u32(original + k as u32) {
                                        *last = c;
                                    }
                                }
                                map.insert(code, chars.iter().collect());
                            }
                            i += 3;
                        }
                        Token::Open => {
                            i += 3;
                            let mut code = lo;
                            while i < tokens.len() {
                                match &tokens[i] {
                                    Token::Hex(dst) => {
                                        if code <= hi {
                                            map.insert(code, utf16be_to_string(dst));
                                        }
                                        code += 1;
                                        i += 1;
                                    }
                                    Token::Close => {
                                        i += 1;
                                        break;
                                    }
                                    _ => break,
                                }
                            }
                        }
                        _ => break,
                    }
                }
            }
            _ => i += 1,
        }
    }
    map
}
