use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};
use std::fs;

fn create_simple_pdf(path: &str, ops: Vec<Operation>) {
    create_multipage_pdf(path, vec![ops]);
}

fn create_multipage_pdf(path: &str, pages_ops: Vec<Vec<Operation>>) {
    let mut doc = Document::with_version("1.7");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    let mut kids = Vec::new();
    for ops in pages_ops {
        let content = Content { operations: ops };
        let content_stream = Stream::new(dictionary! {}, content.encode().unwrap());
        let content_id = doc.add_object(content_stream);

        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "Contents" => content_id,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            "Resources" => dictionary! {
                "Font" => dictionary! {
                    "F1" => font_id,
                },
            },
        });
        kids.push(page_id.into());
    }

    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => kids.clone(),
        "Count" => kids.len() as i64,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    doc.save(path).unwrap();
}

fn text_op(x: i64, y: i64, size: i64, text: &str) -> Vec<Operation> {
    vec![
        Operation::new("BT", vec![]),
        Operation::new("Tf", vec!["F1".into(), size.into()]),
        Operation::new("Tm", vec![1.into(), 0.into(), 0.into(), 1.into(), x.into(), y.into()]),
        Operation::new("Tj", vec![Object::string_literal(text)]),
        Operation::new("ET", vec![]),
    ]
}

#[test]
fn generate_all_fixtures() {
    fs::create_dir_all("tests/fixtures").unwrap();

    // 1. Single Column PDF with Heading and Paragraph
    let mut ops1 = Vec::new();
    ops1.extend(text_op(50, 750, 20, "Single Column Document"));
    ops1.extend(text_op(50, 700, 11, "This is a simple single column paragraph demonstrating clean extraction."));
    create_simple_pdf("tests/fixtures/single_column.pdf", ops1);

    // 2. Table PDF
    let mut ops2 = Vec::new();
    ops2.extend(text_op(50, 750, 11, "Product"));
    ops2.extend(text_op(250, 750, 11, "Price"));
    ops2.extend(text_op(50, 720, 11, "Widget A"));
    ops2.extend(text_op(250, 720, 11, "19.99 EUR"));
    ops2.extend(text_op(50, 690, 11, "Widget B"));
    ops2.extend(text_op(250, 690, 11, "29.99 EUR"));
    create_simple_pdf("tests/fixtures/tables.pdf", ops2);

    // 3. Lists PDF
    let mut ops3 = Vec::new();
    ops3.extend(text_op(50, 750, 11, "- First bullet point"));
    ops3.extend(text_op(50, 725, 11, "- Second bullet point"));
    create_simple_pdf("tests/fixtures/lists.pdf", ops3);

    // 4. Anonymized Multi-Page Business Document Fixture (zero personal data)
    let mut page1 = Vec::new();
    page1.extend(text_op(50, 770, 18, "Musterfirma GmbH - Projektbericht"));
    page1.extend(text_op(50, 740, 11, "Ansprechpartner: Max Mustermann | Musterstrasse 12, 12345 Musterstadt"));
    page1.extend(text_op(50, 722, 11, "Kontakt: info@example.com | Vorgang: PRJ-2026-001"));
    page1.extend(text_op(50, 685, 14, "1. Zusammenfassung"));
    page1.extend(text_op(50, 660, 11, "Dieses Beispieldokument prueft die Strukturtreue bei mehrseitigen Geschaeftsbriefen."));
    page1.extend(text_op(50, 642, 11, "Es enthaelt Ueberschriften, Listen, Tabellen und Fliesstext ohne personenbezogene Daten."));
    page1.extend(text_op(50, 605, 14, "2. Meilensteine"));
    page1.extend(text_op(50, 580, 11, "- Analyse der PDF-Content-Streams abgeschlossen"));
    page1.extend(text_op(50, 562, 11, "- Heuristiken fuer Tabellen und Spalten implementiert"));
    page1.extend(text_op(50, 544, 11, "- Automatisierte Roundtrip-Tests bestanden"));

    let mut page2 = Vec::new();
    page2.extend(text_op(50, 770, 14, "3. Kostenuebersicht"));
    page2.extend(text_op(50, 735, 11, "Position"));
    page2.extend(text_op(240, 735, 11, "Kategorie"));
    page2.extend(text_op(410, 735, 11, "Betrag"));
    page2.extend(text_op(50, 710, 11, "Core-Engine"));
    page2.extend(text_op(240, 710, 11, "Entwicklung"));
    page2.extend(text_op(410, 710, 11, "0.00 EUR"));
    page2.extend(text_op(50, 685, 11, "Desktop-UI"));
    page2.extend(text_op(240, 685, 11, "Frontend"));
    page2.extend(text_op(410, 685, 11, "0.00 EUR"));
    page2.extend(text_op(50, 640, 11, "Mit freundlichen Gruessen"));
    page2.extend(text_op(50, 622, 11, "Musterfirma GmbH"));

    create_multipage_pdf("tests/fixtures/sample_document.pdf", vec![page1, page2]);

    println!("Generated test PDF fixtures successfully.");
}
