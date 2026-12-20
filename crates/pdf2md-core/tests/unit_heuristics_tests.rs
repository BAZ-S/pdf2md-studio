use pdf2md_core::heuristics::code_blocks::is_monospace_line;
use pdf2md_core::heuristics::columns::{segment_spans_into_reading_lines, TextLine};
use pdf2md_core::heuristics::footnotes::extract_page_footnotes;
use pdf2md_core::heuristics::headers_footers::filter_headers_and_footers;
use pdf2md_core::heuristics::headings::{build_heading_clusters, classify_heading, determine_body_size};
use pdf2md_core::heuristics::inline::{build_inlines_from_spans, merge_adjacent_inlines};
use pdf2md_core::heuristics::lists::{calculate_indent_level, detect_list_marker, ListMarkerType};
use pdf2md_core::heuristics::ocr::{check_ocr_availability, is_scanned_page};
use pdf2md_core::heuristics::paragraphs::{can_join_cross_page_paragraphs, dehyphenate_and_join, merge_inlines_with_dehyphenation};
use pdf2md_core::heuristics::tables::try_detect_table;
use pdf2md_core::model::{Block, FootnoteDef, Inline, TableCell};
use pdf2md_core::raw::{LinkAnnotation, PageData, Rect, TextSpan};

#[test]
fn test_heuristic_dehyphenation() {
    // Standard syllable break
    assert_eq!(dehyphenate_and_join("Doku-", "ment"), "Dokument");
    assert_eq!(dehyphenate_and_join("Infor-", "mation"), "Information");
    assert_eq!(dehyphenate_and_join("An-", "passung"), "Anpassung");
    // Soft hyphen
    assert_eq!(dehyphenate_and_join("Doku\u{00AD}", "ment"), "Dokument");
    // Normal words without hyphen
    assert_eq!(dehyphenate_and_join("Hello", "World"), "Hello World");
    // Compound with uppercase
    assert_eq!(dehyphenate_and_join("Baden-", "Württemberg"), "Baden-Württemberg");
}

#[test]
fn test_heuristic_cross_page_paragraph_joining() {
    assert!(can_join_cross_page_paragraphs(
        "Dies ist ein Satz, der am Ende der Seite noch nicht ganz zu",
        "Ende geschrieben ist und hier weitergeht."
    ));
    assert!(can_join_cross_page_paragraphs(
        "Wir planen die Fertig-",
        "stellung bis Ende des Monats."
    ));
    // Should NOT join if previous ended with full stop
    assert!(!can_join_cross_page_paragraphs(
        "Dies ist ein vollständiger Satz.",
        "Ein neuer Satz auf der nächsten Seite."
    ));
}

#[test]
fn test_heuristic_heading_classification() {
    let pages = vec![PageData {
        page_number: 1,
        width: 595.0,
        height: 842.0,
        spans: vec![
            TextSpan {
                text: "Body text lorem ipsum dolor sit amet".to_string(),
                bbox: Rect::new(50.0, 100.0, 300.0, 111.0),
                font_name: "Arial".to_string(),
                font_size: 11.0,
                is_bold: false,
                is_italic: false,
                is_monospace: false,
            },
            TextSpan {
                text: "Document Title".to_string(),
                bbox: Rect::new(50.0, 50.0, 200.0, 74.0),
                font_name: "Arial-Bold".to_string(),
                font_size: 24.0,
                is_bold: true,
                is_italic: false,
                is_monospace: false,
            },
        ],
        links: vec![],
        images: vec![],
    }];

    let body_size = determine_body_size(&pages);
    assert_eq!(body_size, 11.0);

    let clusters = build_heading_clusters(&pages, body_size);
    assert!(!clusters.is_empty());
    assert_eq!(clusters[0].level, 1);

    let heading_line = TextLine::new(vec![TextSpan {
        text: "Document Title".to_string(),
        bbox: Rect::new(50.0, 50.0, 200.0, 74.0),
        font_name: "Arial-Bold".to_string(),
        font_size: 24.0,
        is_bold: true,
        is_italic: false,
        is_monospace: false,
    }]);

    let level = classify_heading(&heading_line, body_size, &clusters);
    assert_eq!(level, Some(1));
}

#[test]
fn test_heuristic_lists() {
    // Bullet marker
    let m1 = detect_list_marker("• Erstes Listenelement").unwrap();
    assert_eq!(m1.marker_type, ListMarkerType::Bullet);

    // Numbered marker
    let m2 = detect_list_marker("1. Erster Punkt").unwrap();
    assert_eq!(m2.marker_type, ListMarkerType::Ordered(1));

    // Checkbox markers
    let m3 = detect_list_marker("☐ Nicht angekreuzt").unwrap();
    assert_eq!(m3.marker_type, ListMarkerType::Checkbox(false));

    let m4 = detect_list_marker("☑ Angekreuzt").unwrap();
    assert_eq!(m4.marker_type, ListMarkerType::Checkbox(true));

    // Indentation levels
    assert_eq!(calculate_indent_level(50.0, 50.0), 0);
    assert_eq!(calculate_indent_level(70.0, 50.0), 1);
    assert_eq!(calculate_indent_level(90.0, 50.0), 2);
}

#[test]
fn test_heuristic_code_block() {
    let line = TextLine::new(vec![TextSpan {
        text: "fn main() { println!(\"Hello\"); }".to_string(),
        bbox: Rect::new(50.0, 100.0, 300.0, 110.0),
        font_name: "Courier-New".to_string(),
        font_size: 10.0,
        is_bold: false,
        is_italic: false,
        is_monospace: true,
    }]);

    assert!(is_monospace_line(&line));
}

#[test]
fn test_heuristic_table_detection() {
    let row1 = TextLine::new(vec![
        TextSpan {
            text: "Spalte A".to_string(),
            bbox: Rect::new(50.0, 100.0, 150.0, 112.0),
            font_name: "Arial".to_string(),
            font_size: 11.0,
            is_bold: true,
            is_italic: false,
            is_monospace: false,
        },
        TextSpan {
            text: "Spalte B".to_string(),
            bbox: Rect::new(200.0, 100.0, 300.0, 112.0),
            font_name: "Arial".to_string(),
            font_size: 11.0,
            is_bold: true,
            is_italic: false,
            is_monospace: false,
        },
    ]);

    let row2 = TextLine::new(vec![
        TextSpan {
            text: "Wert 1".to_string(),
            bbox: Rect::new(50.0, 120.0, 150.0, 132.0),
            font_name: "Arial".to_string(),
            font_size: 11.0,
            is_bold: false,
            is_italic: false,
            is_monospace: false,
        },
        TextSpan {
            text: "Wert 2".to_string(),
            bbox: Rect::new(200.0, 120.0, 300.0, 132.0),
            font_name: "Arial".to_string(),
            font_size: 11.0,
            is_bold: false,
            is_italic: false,
            is_monospace: false,
        },
    ]);

    let row3 = TextLine::new(vec![
        TextSpan {
            text: "Wert 3".to_string(),
            bbox: Rect::new(50.0, 140.0, 150.0, 152.0),
            font_name: "Arial".to_string(),
            font_size: 11.0,
            is_bold: false,
            is_italic: false,
            is_monospace: false,
        },
        TextSpan {
            text: "Wert 4".to_string(),
            bbox: Rect::new(200.0, 140.0, 300.0, 152.0),
            font_name: "Arial".to_string(),
            font_size: 11.0,
            is_bold: false,
            is_italic: false,
            is_monospace: false,
        },
    ]);

    let lines = vec![row1, row2, row3];
    let detected = try_detect_table(&lines);
    assert!(detected.is_some());
    let (table, consumed) = detected.unwrap();
    assert_eq!(consumed, 3);
    assert_eq!(table.headers.len(), 2);
    assert_eq!(table.rows.len(), 2);
}

#[test]
fn test_heuristic_headers_footers() {
    let p1 = PageData {
        page_number: 1,
        width: 595.0,
        height: 842.0,
        spans: vec![
            TextSpan {
                text: "Header XYZ".to_string(),
                bbox: Rect::new(50.0, 40.0, 200.0, 52.0),
                font_name: "Arial".to_string(),
                font_size: 10.0,
                is_bold: false,
                is_italic: false,
                is_monospace: false,
            },
            TextSpan {
                text: "Important document content on page 1".to_string(),
                bbox: Rect::new(50.0, 200.0, 400.0, 212.0),
                font_name: "Arial".to_string(),
                font_size: 11.0,
                is_bold: false,
                is_italic: false,
                is_monospace: false,
            },
            TextSpan {
                text: "Seite 1 von 2".to_string(),
                bbox: Rect::new(250.0, 800.0, 350.0, 812.0),
                font_name: "Arial".to_string(),
                font_size: 9.0,
                is_bold: false,
                is_italic: false,
                is_monospace: false,
            },
        ],
        links: vec![],
        images: vec![],
    };

    let p2 = PageData {
        page_number: 2,
        width: 595.0,
        height: 842.0,
        spans: vec![
            TextSpan {
                text: "Header XYZ".to_string(),
                bbox: Rect::new(50.0, 40.0, 200.0, 52.0),
                font_name: "Arial".to_string(),
                font_size: 10.0,
                is_bold: false,
                is_italic: false,
                is_monospace: false,
            },
            TextSpan {
                text: "Important document content on page 2".to_string(),
                bbox: Rect::new(50.0, 200.0, 400.0, 212.0),
                font_name: "Arial".to_string(),
                font_size: 11.0,
                is_bold: false,
                is_italic: false,
                is_monospace: false,
            },
            TextSpan {
                text: "Seite 2 von 2".to_string(),
                bbox: Rect::new(250.0, 800.0, 350.0, 812.0),
                font_name: "Arial".to_string(),
                font_size: 9.0,
                is_bold: false,
                is_italic: false,
                is_monospace: false,
            },
        ],
        links: vec![],
        images: vec![],
    };

    let res = filter_headers_and_footers(vec![p1, p2]);
    assert_eq!(res.removed_count, 4); // 2 headers + 2 page numbers
    assert_eq!(res.filtered_pages[0].spans.len(), 1);
    assert_eq!(res.filtered_pages[1].spans.len(), 1);
    assert_eq!(res.filtered_pages[0].spans[0].text, "Important document content on page 1");
}

#[test]
fn test_heuristic_inlines_and_links() {
    let spans = vec![
        TextSpan {
            text: "Besuchen Sie unsere ".to_string(),
            bbox: Rect::new(50.0, 100.0, 150.0, 112.0),
            font_name: "Arial".to_string(),
            font_size: 11.0,
            is_bold: false,
            is_italic: false,
            is_monospace: false,
        },
        TextSpan {
            text: "Webseite".to_string(),
            bbox: Rect::new(155.0, 100.0, 210.0, 112.0),
            font_name: "Arial-Bold".to_string(),
            font_size: 11.0,
            is_bold: true,
            is_italic: false,
            is_monospace: false,
        },
    ];

    let links = vec![LinkAnnotation {
        bbox: Rect::new(150.0, 95.0, 215.0, 115.0),
        uri: "https://example.com".to_string(),
    }];

    let inlines = build_inlines_from_spans(&spans, &links);
    assert_eq!(inlines.len(), 2);
    match &inlines[1] {
        Inline::Link { text, url } => {
            assert_eq!(url, "https://example.com");
            assert!(matches!(text[0], Inline::Bold(_)));
        }
        _ => panic!("Expected link inline"),
    }
}
