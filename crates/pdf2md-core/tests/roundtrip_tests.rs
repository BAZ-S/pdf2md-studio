use pdf2md_core::pdf_parser::{parse_pdf_file, ConversionOptions};
use pdf2md_core::markdown_writer::{render_markdown, MarkdownOptions};
use pdf2md_core::stats::evaluate_fidelity;

#[test]
fn test_roundtrip_single_column() {
    let options = ConversionOptions::default();
    let model = parse_pdf_file("tests/fixtures/single_column.pdf", &options).unwrap();
    let md = render_markdown(&model, &MarkdownOptions::default());
    let report = evaluate_fidelity(&model.to_plain_text(), &md, 0);
    assert!(report.is_faithful, "Single column roundtrip fidelity check failed: {:?}", report);
}

#[test]
fn test_roundtrip_tables() {
    let options = ConversionOptions::default();
    let model = parse_pdf_file("tests/fixtures/tables.pdf", &options).unwrap();
    let md = render_markdown(&model, &MarkdownOptions::default());
    let report = evaluate_fidelity(&model.to_plain_text(), &md, 0);
    assert!(report.is_faithful, "Tables roundtrip fidelity check failed: {:?}", report);
}

#[test]
fn test_roundtrip_lists() {
    let options = ConversionOptions::default();
    let model = parse_pdf_file("tests/fixtures/lists.pdf", &options).unwrap();
    let md = render_markdown(&model, &MarkdownOptions::default());
    let report = evaluate_fidelity(&model.to_plain_text(), &md, 0);
    assert!(report.is_faithful, "Lists roundtrip fidelity check failed: {:?}", report);
}

#[test]
fn test_roundtrip_sample_document_pdf() {
    let options = ConversionOptions::default();
    let model = parse_pdf_file("tests/fixtures/sample_document.pdf", &options).unwrap();
    let md = render_markdown(&model, &MarkdownOptions::default());
    let plain = model.to_plain_text();
    let report = evaluate_fidelity(&plain, &md, 0);
    println!("Sample Document PDF Roundtrip Report:");
    println!("  Raw extracted words: {}", report.raw_extracted_words);
    println!("  Markdown words:      {}", report.markdown_words);
    println!("  Fidelity ratio:      {:.2}", report.effective_fidelity_ratio);
    println!("  Faithful:            {}", report.is_faithful);
    assert!(report.is_faithful, "Sample document PDF roundtrip fidelity check failed: {:?}", report);
}
