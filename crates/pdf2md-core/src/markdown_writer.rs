use crate::model::{Block, DocumentModel, FootnoteDef, Inline, ListItem, TableCell};

#[derive(Debug, Clone)]
pub struct MarkdownOptions {
    pub inline_images_base64: bool,
    pub custom_assets_dir: Option<String>,
}

impl Default for MarkdownOptions {
    fn default() -> Self {
        Self {
            inline_images_base64: false,
            custom_assets_dir: None,
        }
    }
}

pub fn render_markdown(doc: &DocumentModel, options: &MarkdownOptions) -> String {
    let mut out = String::new();

    for block in &doc.blocks {
        render_block(&mut out, block, options);
    }

    if !doc.footnotes.is_empty() {
        if !out.ends_with("\n\n") {
            if out.ends_with('\n') {
                out.push('\n');
            } else {
                out.push_str("\n\n");
            }
        }
        for footnote in &doc.footnotes {
            render_footnote(&mut out, footnote);
        }
    }

    out.trim_end().to_string() + "\n"
}

fn render_block(out: &mut String, block: &Block, options: &MarkdownOptions) {
    match block {
        Block::Heading { level, inlines } => {
            let lvl = (*level).clamp(1, 6);
            for _ in 0..lvl {
                out.push('#');
            }
            out.push(' ');
            out.push_str(&render_inlines(inlines));
            out.push_str("\n\n");
        }
        Block::Paragraph { inlines } => {
            let rendered = render_inlines(inlines);
            let trimmed = rendered.trim();
            if !trimmed.is_empty() {
                out.push_str(trimmed);
                out.push_str("\n\n");
            }
        }
        Block::List { ordered, items } => {
            for (idx, item) in items.iter().enumerate() {
                render_list_item(out, *ordered, idx + 1, item);
            }
            out.push('\n');
        }
        Block::Table {
            headers,
            rows,
            is_complex,
            raw_html,
        } => {
            if *is_complex {
                if let Some(html) = raw_html {
                    out.push_str(html);
                    out.push_str("\n\n");
                    return;
                }
                render_html_table(out, headers, rows);
            } else {
                render_gfm_table(out, headers, rows);
            }
            out.push('\n');
        }
        Block::CodeBlock { language, code } => {
            out.push_str("```");
            if let Some(lang) = language {
                out.push_str(lang);
            }
            out.push('\n');
            out.push_str(code);
            if !code.ends_with('\n') {
                out.push('\n');
            }
            out.push_str("```\n\n");
        }
        Block::Image {
            id,
            alt,
            caption,
            relative_path,
            data_base64,
            ..
        } => {
            let img_src = if options.inline_images_base64 {
                if let Some(b64) = data_base64 {
                    format!("data:image/png;base64,{}", b64)
                } else {
                    relative_path.clone().unwrap_or_else(|| format!("assets/{}.png", id))
                }
            } else if let Some(custom_dir) = &options.custom_assets_dir {
                format!("{}/{}.png", custom_dir.trim_end_matches('/'), id)
            } else {
                relative_path.clone().unwrap_or_else(|| format!("assets/{}.png", id))
            };

            out.push_str(&format!("![{}]({})\n", alt, img_src));
            if let Some(cap) = caption {
                out.push_str(&format!("*{ }*\n", cap.trim()));
            }
            out.push('\n');
        }
        Block::ThematicBreak => {
            out.push_str("---\n\n");
        }
        Block::FootnoteDef(def) => {
            render_footnote(out, def);
        }
    }
}

fn render_list_item(out: &mut String, ordered: bool, num: usize, item: &ListItem) {
    let indent = "  ".repeat(item.indent_level);
    out.push_str(&indent);
    if ordered {
        out.push_str(&format!("{}. ", num));
    } else {
        out.push_str("- ");
    }
    out.push_str(render_inlines(&item.inlines).trim());
    out.push('\n');
}

fn render_gfm_table(out: &mut String, headers: &[TableCell], rows: &[Vec<TableCell>]) {
    let col_count = headers
        .len()
        .max(rows.iter().map(|r| r.len()).max().unwrap_or(0));
    if col_count == 0 {
        return;
    }

    out.push('|');
    for i in 0..col_count {
        let cell_text = headers
            .get(i)
            .map(|c| sanitize_gfm_cell(&render_inlines(&c.content)))
            .unwrap_or_default();
        out.push_str(&format!(" {} |", cell_text));
    }
    out.push('\n');

    out.push('|');
    for _ in 0..col_count {
        out.push_str(" --- |");
    }
    out.push('\n');

    for row in rows {
        out.push('|');
        for i in 0..col_count {
            let cell_text = row
                .get(i)
                .map(|c| sanitize_gfm_cell(&render_inlines(&c.content)))
                .unwrap_or_default();
            out.push_str(&format!(" {} |", cell_text));
        }
        out.push('\n');
    }
}

fn render_html_table(out: &mut String, headers: &[TableCell], rows: &[Vec<TableCell>]) {
    out.push_str("<table>\n");
    if !headers.is_empty() {
        out.push_str("  <thead>\n    <tr>\n");
        for h in headers {
            let span_attrs = format_spans(h.colspan, h.rowspan);
            out.push_str(&format!(
                "      <th{}>{}</th>\n",
                span_attrs,
                render_inlines(&h.content)
            ));
        }
        out.push_str("    </tr>\n  </thead>\n");
    }

    if !rows.is_empty() {
        out.push_str("  <tbody>\n");
        for row in rows {
            out.push_str("    <tr>\n");
            for cell in row {
                let span_attrs = format_spans(cell.colspan, cell.rowspan);
                out.push_str(&format!(
                    "      <td{}>{}</td>\n",
                    span_attrs,
                    render_inlines(&cell.content)
                ));
            }
            out.push_str("    </tr>\n");
        }
        out.push_str("  </tbody>\n");
    }
    out.push_str("</table>\n");
}

fn format_spans(colspan: usize, rowspan: usize) -> String {
    let mut attrs = String::new();
    if colspan > 1 {
        attrs.push_str(&format!(" colspan=\"{}\"", colspan));
    }
    if rowspan > 1 {
        attrs.push_str(&format!(" rowspan=\"{}\"", rowspan));
    }
    attrs
}

fn sanitize_gfm_cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ").trim().to_string()
}

fn render_footnote(out: &mut String, def: &FootnoteDef) {
    out.push_str(&format!("[^{}]: {}\n", def.label, render_inlines(&def.inlines).trim()));
}

pub fn render_inlines(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(s) => out.push_str(s),
            Inline::Bold(subs) => {
                let inner = render_inlines(subs);
                render_wrapped(&mut out, "**", "**", &inner);
            }
            Inline::Italic(subs) => {
                let inner = render_inlines(subs);
                render_wrapped(&mut out, "*", "*", &inner);
            }
            Inline::BoldItalic(subs) => {
                let inner = render_inlines(subs);
                render_wrapped(&mut out, "***", "***", &inner);
            }
            Inline::Code(s) => render_wrapped(&mut out, "`", "`", s),
            Inline::Link { text, url } => {
                let inner = render_inlines(text);
                out.push_str(&format!("[{}]({})", inner.trim(), url));
            }
            Inline::FootnoteRef(label) => {
                out.push_str(&format!("[^{}]", label));
            }
            Inline::SoftBreak => out.push(' '),
            Inline::HardBreak => out.push_str("  \n"),
        }
    }
    out
}

fn render_wrapped(out: &mut String, prefix: &str, suffix: &str, content: &str) {
    if content.trim().is_empty() {
        out.push_str(content);
        return;
    }
    let leading_spaces: String = content.chars().take_while(|c| c.is_whitespace()).collect();
    let trailing_spaces: String = content.chars().rev().take_while(|c| c.is_whitespace()).collect();
    let trimmed = content.trim();

    out.push_str(&leading_spaces);
    out.push_str(prefix);
    out.push_str(trimmed);
    out.push_str(suffix);
    out.push_str(&trailing_spaces);
}
