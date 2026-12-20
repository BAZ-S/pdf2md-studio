use pdf2md_core::pdf_parser::{parse_pdf_file, ConversionOptions};
use pdf2md_core::markdown_writer::{render_markdown, MarkdownOptions};

#[test]
fn test_inspect_all() {
    let pdf_path = "tests/fixtures/sample_document.pdf";
    let options = ConversionOptions::default();
    let doc_model = parse_pdf_file(pdf_path, &options).unwrap();
    let md_options = MarkdownOptions::default();
    let md = render_markdown(&doc_model, &md_options);

    println!("Total Markdown length: {} characters", md.len());
    println!("=== Lines 30 to 100 ===");
    for (i, line) in md.lines().enumerate().skip(30).take(70) {
        println!("{:3}: {}", i + 1, line);
    }
}
