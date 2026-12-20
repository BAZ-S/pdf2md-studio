use lopdf::Document;

#[test]
fn test_inspect_test_pdf() {
    let path = "tests/fixtures/sample_document.pdf";
    let doc = match Document::load(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Could not load sample_document.pdf: {:?}", e);
            return;
        }
    };
    println!("Total pages: {}", doc.get_pages().len());
    for (page_num, _page_id) in doc.get_pages() {
        let text = doc.extract_text(&[page_num]).unwrap_or_default();
        println!("Page {}: {} chars", page_num, text.len());
        println!("Sample: {}", text.lines().take(5).collect::<Vec<_>>().join(" | "));
    }
}
