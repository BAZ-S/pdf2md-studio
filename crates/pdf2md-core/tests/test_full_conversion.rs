use pdf2md_core::pdf_parser::{parse_pdf_file, ConversionOptions};
use pdf2md_core::markdown_writer::{render_markdown, MarkdownOptions};
use pdf2md_core::stats::evaluate_fidelity;

#[test]
fn test_convert_test_pdf() {
    let pdf_path = "tests/fixtures/sample_document.pdf";
    let options = ConversionOptions::default();
    let doc_model = parse_pdf_file(pdf_path, &options).expect("Failed to parse sample_document.pdf");

    println!("Parsed document model:");
    println!("Total blocks: {}", doc_model.blocks.len());
    println!("Detected body font size: {}", doc_model.metadata.detected_body_font_size);
    println!("Total footnotes: {}", doc_model.footnotes.len());

    let md_options = MarkdownOptions::default();
    let md = render_markdown(&doc_model, &md_options);

    println!("\n================ GENERATED MARKDOWN PREVIEW (FIRST 1500 CHARS) ================");
    let preview: String = md.chars().take(1500).collect();
    println!("{}", preview);
    println!("================================================================================");

    // Check fidelity against pdftotext or raw text
    let plain_text = doc_model.to_plain_text();
    let report = evaluate_fidelity(&plain_text, &md, 0);
    println!("Fidelity report: raw words = {}, md words = {}, ratio = {:.2}, faithful = {}",
        report.raw_extracted_words, report.markdown_words, report.effective_fidelity_ratio, report.is_faithful);

    assert!(!md.is_empty());
    assert!(doc_model.blocks.len() > 5);
}
