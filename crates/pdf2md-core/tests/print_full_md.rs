use pdf2md_core::pdf_parser::{parse_pdf_file, ConversionOptions};
use pdf2md_core::markdown_writer::{render_markdown, MarkdownOptions};

#[test]
fn print_md() {
    let pdf_path = "tests/fixtures/sample_document.pdf";
    let options = ConversionOptions::default();
    let doc_model = parse_pdf_file(pdf_path, &options).unwrap();
    let md_options = MarkdownOptions::default();
    let md = render_markdown(&doc_model, &md_options);

    std::fs::write("test_converted.md", &md).unwrap();
    println!("Wrote full markdown to test_converted.md (length: {} chars)", md.len());
}
