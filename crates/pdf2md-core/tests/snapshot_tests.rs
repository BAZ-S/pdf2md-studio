use pdf2md_core::pdf_parser::{parse_pdf_file, ConversionOptions};
use pdf2md_core::markdown_writer::{render_markdown, MarkdownOptions};
use std::fs;

#[test]
fn test_snapshot_single_column() {
    let options = ConversionOptions::default();
    let model = parse_pdf_file("tests/fixtures/single_column.pdf", &options).unwrap();
    let md = render_markdown(&model, &MarkdownOptions::default());
    let expected = fs::read_to_string("tests/fixtures/single_column.expected.md").unwrap();
    assert_eq!(md.trim(), expected.trim());
}

#[test]
fn test_snapshot_tables() {
    let options = ConversionOptions::default();
    let model = parse_pdf_file("tests/fixtures/tables.pdf", &options).unwrap();
    let md = render_markdown(&model, &MarkdownOptions::default());
    let expected = fs::read_to_string("tests/fixtures/tables.expected.md").unwrap();
    assert_eq!(md.trim(), expected.trim());
}

#[test]
fn test_snapshot_lists() {
    let options = ConversionOptions::default();
    let model = parse_pdf_file("tests/fixtures/lists.pdf", &options).unwrap();
    let md = render_markdown(&model, &MarkdownOptions::default());
    let expected = fs::read_to_string("tests/fixtures/lists.expected.md").unwrap();
    assert_eq!(md.trim(), expected.trim());
}
