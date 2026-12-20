use crate::raw::{Rect, TextSpan};

#[derive(Debug, Clone)]
pub struct TextLine {
    pub spans: Vec<TextSpan>,
    pub bbox: Rect,
}

impl TextLine {
    pub fn new(spans: Vec<TextSpan>) -> Self {
        let mut x0 = f64::MAX;
        let mut y0 = f64::MAX;
        let mut x1 = f64::MIN;
        let mut y1 = f64::MIN;

        for span in &spans {
            x0 = x0.min(span.bbox.x0);
            y0 = y0.min(span.bbox.y0);
            x1 = x1.max(span.bbox.x1);
            y1 = y1.max(span.bbox.y1);
        }

        Self {
            spans,
            bbox: Rect::new(x0, y0, x1, y1),
        }
    }

    pub fn text(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("")
    }
}

pub fn segment_spans_into_reading_lines(spans: Vec<TextSpan>, page_width: f64) -> Vec<TextLine> {
    if spans.is_empty() {
        return Vec::new();
    }

    let Some((gutter_left, gutter_right)) = find_column_gutter(&spans, page_width) else {
        let mut lines = group_into_lines_internal(spans);
        lines.sort_by(|a, b| a.bbox.y0.total_cmp(&b.bbox.y0));
        return lines;
    };

    // Two-column layout: split the spans first so that left and right lines on the same
    // baseline are never glued together, then read each column top to bottom.
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut spanning = Vec::new();
    for span in spans {
        if span.bbox.x1 <= gutter_right {
            left.push(span);
        } else if span.bbox.x0 >= gutter_left {
            right.push(span);
        } else {
            spanning.push(span);
        }
    }

    let mut left_lines = group_into_lines_internal(left);
    let mut right_lines = group_into_lines_internal(right);
    let mut spanning_lines = group_into_lines_internal(spanning);
    left_lines.sort_by(|a, b| a.bbox.y0.total_cmp(&b.bbox.y0));
    right_lines.sort_by(|a, b| a.bbox.y0.total_cmp(&b.bbox.y0));
    spanning_lines.sort_by(|a, b| a.bbox.y0.total_cmp(&b.bbox.y0));

    // Full-width lines (title, abstract, wide figures captions) cut the page into bands;
    // inside each band the left column is read before the right one.
    let mut result = Vec::new();
    let mut left_iter = left_lines.into_iter().peekable();
    let mut right_iter = right_lines.into_iter().peekable();
    for wide in spanning_lines {
        let cut = wide.bbox.y0;
        while left_iter.peek().map_or(false, |l| l.bbox.y0 < cut) {
            result.extend(left_iter.next());
        }
        while right_iter.peek().map_or(false, |l| l.bbox.y0 < cut) {
            result.extend(right_iter.next());
        }
        result.push(wide);
    }
    result.extend(left_iter);
    result.extend(right_iter);
    result
}

/// Looks for an empty vertical band near the page centre that separates two text columns.
fn find_column_gutter(spans: &[TextSpan], page_width: f64) -> Option<(f64, f64)> {
    if spans.len() < 30 {
        return None;
    }

    let mut best: Option<(usize, f64)> = None;
    let mut x = page_width * 0.35;
    while x <= page_width * 0.65 {
        let crossing = spans.iter().filter(|s| s.bbox.x0 < x - 3.0 && s.bbox.x1 > x + 3.0).count();
        if best.map_or(true, |(c, _)| crossing < c) {
            best = Some((crossing, x));
        }
        x += 2.0;
    }
    let (crossing, gutter_x) = best?;
    if crossing * 8 > spans.len() {
        return None;
    }

    let left: Vec<&TextSpan> = spans.iter().filter(|s| s.bbox.x1 <= gutter_x + 3.0).collect();
    let right: Vec<&TextSpan> = spans.iter().filter(|s| s.bbox.x0 >= gutter_x - 3.0).collect();
    if left.len() < 10 || right.len() < 10 {
        return None;
    }

    // In a real column layout most right-hand lines start at the same left edge.
    let mut starts: Vec<f64> = Vec::new();
    let mut by_baseline: Vec<(f64, f64)> = right.iter().map(|s| (s.bbox.y1, s.bbox.x0)).collect();
    by_baseline.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut last_y = f64::MIN;
    for (y, x0) in by_baseline {
        if (y - last_y).abs() > 2.0 {
            starts.push(x0);
            last_y = y;
        }
    }
    if starts.len() < 8 {
        return None;
    }
    let mut sorted = starts.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let edge = sorted[sorted.len() / 4];
    let aligned = starts.iter().filter(|x0| (**x0 - edge).abs() <= 4.0).count();
    if aligned * 2 < starts.len() {
        return None;
    }

    // Both columns must have a comparable amount of wide text lines, not just a few labels.
    let column_width = |side: &[&TextSpan]| side.iter().map(|s| s.bbox.width()).sum::<f64>();
    let (lw, rw) = (column_width(&left), column_width(&right));
    if lw.min(rw) < lw.max(rw) * 0.2 {
        return None;
    }

    Some((gutter_x - 3.0, gutter_x + 3.0))
}

/// Groups spans into lines by baseline. Large spans define the lines; smaller ones
/// (sub- and superscripts) attach to the nearest line and are marked with `^` / `_`.
fn group_into_lines_internal(mut spans: Vec<TextSpan>) -> Vec<TextLine> {
    if spans.is_empty() {
        return Vec::new();
    }

    spans.sort_by(|a, b| {
        b.font_size
            .total_cmp(&a.font_size)
            .then_with(|| a.bbox.y1.total_cmp(&b.bbox.y1))
            .then_with(|| a.bbox.x0.total_cmp(&b.bbox.x0))
    });

    struct Group {
        baseline: f64,
        size: f64,
        spans: Vec<TextSpan>,
    }
    let mut groups: Vec<Group> = Vec::new();

    for span in spans {
        let baseline = span.bbox.y1;
        let mut best: Option<(usize, f64)> = None;
        for (idx, group) in groups.iter().enumerate() {
            let dist = (group.baseline - baseline).abs();
            let same_size = (group.size - span.font_size).abs() < group.size * 0.1;
            // Same-size text must sit on the baseline; smaller text may be raised or lowered.
            let tolerance = if same_size { group.size * 0.22 } else { group.size * 0.55 };
            if dist <= tolerance && best.map_or(true, |(_, d)| dist < d) {
                // A script must be horizontally close to the text it belongs to.
                let near = same_size
                    || dist <= group.size * 0.12
                    || group.spans.iter().any(|s| {
                        span.bbox.x0 <= s.bbox.x1 + group.size * 1.5 && span.bbox.x1 >= s.bbox.x0 - group.size * 1.5
                    });
                if near {
                    best = Some((idx, dist));
                }
            }
        }
        match best {
            Some((idx, _)) => groups[idx].spans.push(span),
            None => groups.push(Group { baseline, size: span.font_size, spans: vec![span] }),
        }
    }

    groups
        .into_iter()
        .map(|mut group| {
            group.spans.sort_by(|a, b| a.bbox.x0.total_cmp(&b.bbox.x0));
            TextLine::new(finish_line(group.spans, group.baseline, group.size))
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Script {
    None,
    Super,
    Sub,
}

fn finish_line(spans: Vec<TextSpan>, baseline: f64, size: f64) -> Vec<TextSpan> {
    let script_of = |span: &TextSpan| {
        if span.font_size >= size * 0.9 {
            return Script::None;
        }
        let shift = baseline - span.bbox.y1;
        if shift > size * 0.15 {
            Script::Super
        } else if shift < -size * 0.08 {
            Script::Sub
        } else {
            Script::None
        }
    };

    // Merge neighbouring script fragments ("n", "+", "1" → "n+1") before marking them.
    let mut merged: Vec<(TextSpan, Script)> = Vec::new();
    for span in spans {
        let script = script_of(&span);
        if script != Script::None {
            if let Some((prev, prev_script)) = merged.last_mut() {
                if *prev_script == script && span.bbox.x0 - prev.bbox.x1 < size * 0.4 {
                    prev.text.push_str(&span.text);
                    prev.bbox.x1 = prev.bbox.x1.max(span.bbox.x1);
                    continue;
                }
            }
        }
        merged.push((span, script));
    }

    let mut result: Vec<TextSpan> = Vec::with_capacity(merged.len());
    for (mut span, script) in merged {
        let gap = result.last().map(|prev| span.bbox.x0 - prev.bbox.x1);
        if script == Script::Super && result.is_empty() {
            span.text = format!("{} ", span.text.trim());
        } else if script != Script::None && result.last().is_some() {
            let marker = if script == Script::Super { '^' } else { '_' };
            let body = span.text.trim().to_string();
            span.text = if body.chars().count() > 1 { format!("{marker}{{{body}}}") } else { format!("{marker}{body}") };
        }
        // Spans carry no trailing blanks, so word gaps between them are restored here.
        if let (Some(gap), Some(prev)) = (gap, result.last_mut()) {
            let threshold = if script != Script::None { size * 0.3 } else { size * 0.13 };
            if gap > threshold && !prev.text.ends_with(' ') && !span.text.starts_with(' ') {
                prev.text.push(' ');
            }
        }
        result.push(span);
    }
    result
}
