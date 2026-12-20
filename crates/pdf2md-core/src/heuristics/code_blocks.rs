use super::columns::TextLine;

pub struct DetectedCodeBlock {
    pub language: Option<String>,
    pub code: String,
}

pub fn try_detect_code_block(lines: &[TextLine]) -> Option<(DetectedCodeBlock, usize)> {
    if lines.is_empty() {
        return None;
    }

    let mut count = 0;
    for line in lines {
        if is_monospace_line(line) {
            count += 1;
        } else {
            break;
        }
    }

    // A lone monospace line is inline code inside running text, not a listing.
    if count < 2 {
        return None;
    }

    let base_x0 = lines[0..count]
        .iter()
        .map(|l| l.bbox.x0)
        .fold(f64::MAX, f64::min);

    // Width of one character cell, taken from the widest run of monospace text.
    let char_width = lines[..count]
        .iter()
        .flat_map(|l| l.spans.iter())
        .filter(|s| s.text.chars().count() >= 4)
        .map(|s| s.bbox.width() / s.text.trim_end().chars().count().max(1) as f64)
        .fold(None, |best: Option<f64>, w| Some(best.map_or(w, |b| b.min(w))))
        .filter(|w| *w > 1.0)
        .unwrap_or(6.0);
    let pitch = lines[..count]
        .windows(2)
        .map(|w| w[1].bbox.y1 - w[0].bbox.y1)
        .filter(|d| *d > 1.0)
        .fold(f64::MAX, f64::min);

    let mut code_lines = Vec::new();
    for (idx, line) in lines[..count].iter().enumerate() {
        if idx > 0 && pitch < f64::MAX {
            let gap = line.bbox.y1 - lines[idx - 1].bbox.y1;
            let blank = ((gap / pitch).round() as usize).saturating_sub(1).min(3);
            for _ in 0..blank {
                code_lines.push(String::new());
            }
        }
        let mut text = String::new();
        for span in &line.spans {
            let column = ((span.bbox.x0 - base_x0) / char_width).round().max(0.0) as usize;
            let current = text.chars().count();
            if column > current {
                text.push_str(&" ".repeat(column - current));
            }
            text.push_str(span.text.trim_end());
        }
        code_lines.push(text);
    }

    let full_code = code_lines.join("\n");
    let language = guess_language(&full_code);

    Some((
        DetectedCodeBlock {
            language,
            code: full_code,
        },
        count,
    ))
}

pub fn is_monospace_line(line: &TextLine) -> bool {
    if line.spans.is_empty() {
        return false;
    }
    line.spans.iter().all(|s| {
        if s.is_monospace {
            return true;
        }
        let lower = s.font_name.to_lowercase();
        lower.contains("mono")
            || lower.contains("courier")
            || lower.contains("consolas")
            || lower.contains("menlo")
            || lower.contains("sourcecode")
            || lower.contains("fira")
            || lower.contains("cascadia")
            || lower.contains("inconsolata")
    })
}

fn guess_language(code: &str) -> Option<String> {
    let lower = code.to_lowercase();
    if lower.contains("fn ") && lower.contains("let ") {
        Some("rust".to_string())
    } else if lower.contains("def ") && lower.contains("import ") {
        Some("python".to_string())
    } else if lower.contains("function") || lower.contains("const ") || lower.contains("let ") {
        Some("javascript".to_string())
    } else if lower.contains("<html") || lower.contains("</div>") {
        Some("html".to_string())
    } else if lower.contains("select ") && lower.contains(" from ") {
        Some("sql".to_string())
    } else {
        None
    }
}

/// Pseudo-code set with numbered lines ("1: x ← A[p]", "2: …") as produced by LaTeX's
/// algorithmic packages. Kept as a block so that the line structure and nesting survive.
pub fn try_detect_numbered_listing(lines: &[TextLine]) -> Option<(DetectedCodeBlock, usize)> {
    fn line_number(line: &TextLine) -> Option<usize> {
        let text = line.text();
        let (number, _) = text.trim_start().split_once(':')?;
        if number.is_empty() || number.len() > 3 {
            return None;
        }
        number.parse().ok()
    }

    let mut count = 0;
    let mut expected = line_number(lines.first()?)?;
    if expected > 1 {
        return None;
    }
    for line in lines {
        match line_number(line) {
            Some(n) if n == expected => {
                count += 1;
                expected += 1;
            }
            _ => break,
        }
    }
    if count < 3 {
        return None;
    }

    // Nesting depth comes from where the statement starts after the line number.
    let body_start = |line: &TextLine| line.spans.iter().skip(1).map(|s| s.bbox.x0).next();
    let base = lines[..count].iter().filter_map(body_start).fold(f64::MAX, f64::min);
    let unit = lines[0].spans.first().map_or(10.0, |s| s.font_size) * 0.5;

    let mut code_lines = Vec::new();
    for line in &lines[..count] {
        let text = line.text();
        let (number, rest) = text.trim_start().split_once(':').unwrap_or(("", &text));
        let indent = body_start(line).map_or(0, |x| ((x - base) / unit).round().max(0.0) as usize);
        code_lines.push(format!("{:>2}: {}{}", number, " ".repeat(indent), rest.trim()));
    }

    Some((DetectedCodeBlock { language: None, code: code_lines.join("\n") }, count))
}

/// Source code that is not set in a typewriter face (e.g. the default style of LaTeX's
/// listings package) is recognised by its line endings instead.
pub fn try_detect_syntax_listing(lines: &[TextLine], pitch: f64) -> Option<(DetectedCodeBlock, usize)> {
    fn looks_like_code(text: &str) -> (bool, bool) {
        let t = text.trim().replace('∗', "*");
        let t = t.as_str();
        let statement = t.ends_with(';') || t.ends_with('{') || t.ends_with('}');
        let other = t.ends_with("*/")
            || t.starts_with("//")
            || t.starts_with("/*")
            || t.starts_with("#include")
            || t.starts_with("#define")
            || t == "..."
            || t == ". . ."
            || t == "…";
        (statement || other, statement)
    }

    let mut count = 0;
    let mut statements = 0;
    for (idx, line) in lines.iter().enumerate() {
        if idx > 0 {
            let gap = line.bbox.y1 - lines[idx - 1].bbox.y1;
            if gap <= 0.0 || gap > pitch * 2.6 {
                break;
            }
        }
        let (code, statement) = looks_like_code(&line.text());
        if !code {
            break;
        }
        count += 1;
        statements += statement as usize;
    }
    if count < 3 || statements < 2 {
        return None;
    }

    let base = lines[..count].iter().map(|l| l.bbox.x0).fold(f64::MAX, f64::min);
    let unit = lines[0].spans.first().map_or(10.0, |s| s.font_size) * 0.6;
    let mut code_lines = Vec::new();
    for (idx, line) in lines[..count].iter().enumerate() {
        if idx > 0 && line.bbox.y1 - lines[idx - 1].bbox.y1 > pitch * 1.6 {
            code_lines.push(String::new());
        }
        let indent = ((line.bbox.x0 - base) / unit).round().max(0.0) as usize;
        code_lines.push(format!("{}{}", " ".repeat(indent), line.text().trim()));
    }
    // TeX sets these as math symbols; in source code they are plain ASCII.
    let code = code_lines.join("\n").replace('∗', "*").replace('−', "-");
    let language = guess_language(&code);
    Some((DetectedCodeBlock { language, code }, count))
}
