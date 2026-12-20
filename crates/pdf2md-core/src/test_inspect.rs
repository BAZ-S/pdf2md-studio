use lopdf::Document;

pub fn inspect_pdf(path: &str) {
    let doc = Document::load(path).expect("Failed to load PDF");
    println!("Pages count: {}", doc.get_pages().len());
    for (page_num, page_id) in doc.get_pages().iter().take(2) {
        println!("--- Page {} (ID: {:?}) ---", page_num, page_id);
        let text = doc.extract_text(&[*page_num]).unwrap_or_default();
        println!("Extracted text preview (first 200 chars):\n{}", &text.chars().take(200).collect::<String>());
    }
}
