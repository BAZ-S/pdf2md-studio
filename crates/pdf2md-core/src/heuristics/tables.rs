use crate::model::{inlines_to_plain_text, Inline, TableCell};
use super::columns::TextLine;

#[derive(Debug, Clone)]
pub struct DetectedTable {
    pub headers: Vec<TableCell>,
    pub rows: Vec<Vec<TableCell>>,
    pub is_complex: bool,
    pub raw_html: Option<String>,
}

pub fn try_detect_table(lines: &[TextLine]) -> Option<(DetectedTable, usize)> {
    if lines.len() < 2 {
        return None;
    }

    let mut table_line_count = 0;
    for (idx, line) in lines.iter().enumerate() {
        // Rows of one table follow each other closely.
        let close = idx == 0 || {
            let gap = line.bbox.y1 - lines[idx - 1].bbox.y1;
            gap > 0.0 && gap < line.bbox.height().max(8.0) * 3.5
        };
        if close && is_table_row_candidate(line) {
            table_line_count += 1;
        } else {
            break;
        }
    }

    if table_line_count < 2 {
        return None;
    }

    // Columns are the horizontal bands that stay free of text in every row.
    let mut intervals: Vec<(f64, f64)> = lines[..table_line_count]
        .iter()
        .flat_map(|l| l.spans.iter())
        .filter(|s| !s.text.trim().is_empty())
        .map(|s| (s.bbox.x0, s.bbox.x1))
        .collect();
    intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut columns: Vec<(f64, f64)> = Vec::new();
    for (x0, x1) in intervals {
        match columns.last_mut() {
            Some(last) if x0 <= last.1 + 4.0 => last.1 = last.1.max(x1),
            _ => columns.push((x0, x1)),
        }
    }

    if columns.len() < 2 {
        return None;
    }

    let mut raw_rows: Vec<Vec<TableCell>> = Vec::new();

    for line in &lines[..table_line_count] {
        let mut row_cells: Vec<TableCell> = vec![TableCell::simple(""); columns.len()];
        let mut occupied = vec![false; columns.len()];

        for span in &line.spans {
            let center = (span.bbox.x0 + span.bbox.x1) / 2.0;
            let col_idx = columns.iter().position(|(x0, x1)| center >= *x0 - 0.5 && center <= *x1 + 0.5);
            if let Some(col_idx) = col_idx {
                let trimmed = span.text.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if occupied[col_idx] {
                    let existing = &mut row_cells[col_idx];
                    let glue = if trimmed.starts_with('^') || trimmed.starts_with('_') { "" } else { " " };
                    existing.content.push(Inline::Text(format!("{glue}{trimmed}")));
                } else {
                    row_cells[col_idx] = TableCell::with_inlines(vec![Inline::Text(trimmed.to_string())]);
                    occupied[col_idx] = true;
                }
            }
        }
        raw_rows.push(row_cells);
    }

    // A table needs rows that really share columns: most rows must fill at least two cells,
    // and at least two columns must be used by more than one row.
    let multi_cell_rows = raw_rows
        .iter()
        .filter(|row| row.iter().filter(|c| !c.content.is_empty()).count() >= 2)
        .count();
    let shared_columns = (0..columns.len())
        .filter(|&c| raw_rows.iter().filter(|row| !row[c].content.is_empty()).count() >= 2)
        .count();
    if multi_cell_rows * 3 < raw_rows.len() * 2 || shared_columns < 2 {
        return None;
    }

    // Identify and remove columns that are completely empty
    let num_cols = columns.len();
    let mut keep_col = vec![false; num_cols];

    for row in &raw_rows {
        for (c_idx, cell) in row.iter().enumerate() {
            let text = inlines_to_plain_text(&cell.content).trim().to_string();
            if !text.is_empty() {
                keep_col[c_idx] = true;
            }
        }
    }

    let active_col_count = keep_col.iter().filter(|&&k| k).count();
    if active_col_count < 2 {
        return None;
    }

    // Filter rows: only keep columns that have data, and remove completely empty rows
    let mut filtered_rows: Vec<Vec<TableCell>> = Vec::new();

    for row in raw_rows {
        let mut cleaned_row = Vec::new();
        let mut has_content = false;
        for (c_idx, cell) in row.into_iter().enumerate() {
            if keep_col[c_idx] {
                let text = inlines_to_plain_text(&cell.content).trim().to_string();
                if !text.is_empty() {
                    has_content = true;
                }
                cleaned_row.push(cell);
            }
        }
        if has_content {
            filtered_rows.push(cleaned_row);
        }
    }

    if filtered_rows.len() < 2 {
        return None;
    }

    let headers = filtered_rows.remove(0);

    // If cells are simple text without complex HTML or linebreaks, keep as clean GFM
    Some((
        DetectedTable {
            headers,
            rows: filtered_rows,
            is_complex: false,
            raw_html: None,
        },
        table_line_count,
    ))
}

pub fn is_table_row_candidate(line: &TextLine) -> bool {
    if line.spans.len() >= 2 {
        for i in 0..line.spans.len() - 1 {
            let gap = line.spans[i + 1].bbox.x0 - line.spans[i].bbox.x1;
            let size = line.spans[i].font_size.max(line.spans[i + 1].font_size);
            if gap >= (size * 1.3).max(10.0) {
                return true;
            }
        }
    }
    false
}
