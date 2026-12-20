use pdf2md_core::pdf_parser::{parse_pdf_file, ConversionOptions};

#[test]
fn test_inspect_page1() {
    let pdf_path = "tests/fixtures/sample_document.pdf";
    let options = ConversionOptions::default();
    let doc_model = parse_pdf_file(pdf_path, &options).unwrap();
    for (i, block) in doc_model.blocks.iter().take(15).enumerate() {
        println!("Block {}: {:?}", i, block);
    }
}
