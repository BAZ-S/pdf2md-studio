use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DocumentModel {
    pub metadata: DocumentMetadata,
    pub blocks: Vec<Block>,
    pub footnotes: Vec<FootnoteDef>,
}

impl DocumentModel {
    pub fn new() -> Self {
        Self {
            metadata: DocumentMetadata::default(),
            blocks: Vec::new(),
            footnotes: Vec::new(),
        }
    }

    pub fn word_count(&self) -> usize {
        let mut count = 0;
        for block in &self.blocks {
            count += block.word_count();
        }
        for footnote in &self.footnotes {
            count += footnote.word_count();
        }
        count
    }

    pub fn to_plain_text(&self) -> String {
        let mut out = String::new();
        for block in &self.blocks {
            out.push_str(&block.to_plain_text());
            out.push('\n');
        }
        out
    }
}

impl Default for DocumentModel {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct DocumentMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub total_pages: usize,
    pub detected_body_font_size: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Block {
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    Paragraph {
        inlines: Vec<Inline>,
    },
    List {
        ordered: bool,
        items: Vec<ListItem>,
    },
    Table {
        headers: Vec<TableCell>,
        rows: Vec<Vec<TableCell>>,
        is_complex: bool,
        raw_html: Option<String>,
    },
    CodeBlock {
        language: Option<String>,
        code: String,
    },
    Image {
        id: String,
        alt: String,
        caption: Option<String>,
        relative_path: Option<String>,
        data_base64: Option<String>,
        width: Option<u32>,
        height: Option<u32>,
    },
    ThematicBreak,
    FootnoteDef(FootnoteDef),
}

impl Block {
    pub fn word_count(&self) -> usize {
        self.to_plain_text().split_whitespace().count()
    }

    pub fn to_plain_text(&self) -> String {
        match self {
            Block::Heading { inlines, .. } => inlines_to_plain_text(inlines),
            Block::Paragraph { inlines } => inlines_to_plain_text(inlines),
            Block::List { items, .. } => items
                .iter()
                .map(|item| inlines_to_plain_text(&item.inlines))
                .collect::<Vec<_>>()
                .join("\n"),
            Block::Table { headers, rows, .. } => {
                let mut lines = Vec::new();
                let header_line = headers
                    .iter()
                    .map(|c| inlines_to_plain_text(&c.content))
                    .collect::<Vec<_>>()
                    .join(" ");
                if !header_line.is_empty() {
                    lines.push(header_line);
                }
                for row in rows {
                    lines.push(
                        row.iter()
                            .map(|c| inlines_to_plain_text(&c.content))
                            .collect::<Vec<_>>()
                            .join(" "),
                    );
                }
                lines.join("\n")
            }
            Block::CodeBlock { code, .. } => code.clone(),
            Block::Image { alt, caption, .. } => {
                let mut s = alt.clone();
                if let Some(c) = caption {
                    s.push(' ');
                    s.push_str(c);
                }
                s
            }
            Block::ThematicBreak => String::new(),
            Block::FootnoteDef(def) => def.to_plain_text(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ListItem {
    pub indent_level: usize,
    pub inlines: Vec<Inline>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TableCell {
    pub content: Vec<Inline>,
    pub colspan: usize,
    pub rowspan: usize,
}

impl TableCell {
    pub fn simple(text: &str) -> Self {
        Self {
            content: vec![Inline::Text(text.to_string())],
            colspan: 1,
            rowspan: 1,
        }
    }

    pub fn with_inlines(inlines: Vec<Inline>) -> Self {
        Self {
            content: inlines,
            colspan: 1,
            rowspan: 1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FootnoteDef {
    pub label: String,
    pub inlines: Vec<Inline>,
}

impl FootnoteDef {
    pub fn word_count(&self) -> usize {
        self.to_plain_text().split_whitespace().count()
    }

    pub fn to_plain_text(&self) -> String {
        format!("{}: {}", self.label, inlines_to_plain_text(&self.inlines))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Inline {
    Text(String),
    Bold(Vec<Inline>),
    Italic(Vec<Inline>),
    BoldItalic(Vec<Inline>),
    Code(String),
    Link {
        text: Vec<Inline>,
        url: String,
    },
    FootnoteRef(String),
    SoftBreak,
    HardBreak,
}

pub fn inlines_to_plain_text(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(s) | Inline::Code(s) => out.push_str(s),
            Inline::Bold(subs) | Inline::Italic(subs) | Inline::BoldItalic(subs) => {
                out.push_str(&inlines_to_plain_text(subs));
            }
            Inline::Link { text, .. } => {
                out.push_str(&inlines_to_plain_text(text));
            }
            Inline::FootnoteRef(label) => {
                out.push_str(&format!("[^{}]", label));
            }
            Inline::SoftBreak => out.push(' '),
            Inline::HardBreak => out.push('\n'),
        }
    }
    out
}
