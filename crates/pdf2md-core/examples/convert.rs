use pdf2md_core::markdown_writer::{render_markdown, MarkdownOptions};
use pdf2md_core::pdf_parser::{parse_pdf_file, ConversionOptions};
use pdf2md_core::stats::evaluate_fidelity;

// Usage: cargo run --release --example convert -- <in.pdf> [out.md]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let Some(input) = args.get(1) else {
        eprintln!("usage: convert <in.pdf> [out.md]");
        std::process::exit(2);
    };
    let options = ConversionOptions { enable_ocr: false, ..ConversionOptions::default() };
    match parse_pdf_file(input, &options) {
        Ok(model) => {
            let md = render_markdown(&model, &MarkdownOptions::default());
            let report = evaluate_fidelity(&model.to_plain_text(), &md, 0);
            eprintln!(
                "pages={} raw_words={} md_words={} fidelity={:.2}",
                model.metadata.total_pages, report.raw_extracted_words, report.markdown_words, report.effective_fidelity_ratio
            );
            match args.get(2) {
                Some(out) => std::fs::write(out, md).expect("write failed"),
                None => println!("{}", md),
            }
        }
        Err(e) => {
            eprintln!("ERROR: {}", e);
            std::process::exit(1);
        }
    }
}
