use pdf2md_core::fonts::{glyph_name_to_unicode, parse_to_unicode};
use pdf2md_core::stats::evaluate_fidelity;

#[test]
fn glyph_names_resolve_to_unicode() {
    assert_eq!(glyph_name_to_unicode("germandbls").as_deref(), Some("ß"));
    assert_eq!(glyph_name_to_unicode("adieresis").as_deref(), Some("ä"));
    assert_eq!(glyph_name_to_unicode("uni20AC").as_deref(), Some("€"));
    assert_eq!(glyph_name_to_unicode("f_i").as_deref(), Some("fi"));
    assert_eq!(glyph_name_to_unicode("summationdisplay").as_deref(), Some("∑"));
    assert_eq!(glyph_name_to_unicode("a.sc").as_deref(), Some("a"));
    assert_eq!(glyph_name_to_unicode(".notdef"), None);
}

#[test]
fn to_unicode_cmap_chars_and_ranges() {
    let cmap = b"1 begincodespacerange <00> <FF> endcodespacerange\n\
        2 beginbfchar\n<01> <00E4>\n<02> <00660069>\nendbfchar\n\
        2 beginbfrange\n<41> <43> <0061>\n<50> <51> [<03B1> <03B2>]\nendbfrange";
    let map = parse_to_unicode(cmap);
    assert_eq!(map.get(&0x01).map(String::as_str), Some("ä"));
    assert_eq!(map.get(&0x02).map(String::as_str), Some("fi"));
    assert_eq!(map.get(&0x42).map(String::as_str), Some("b"));
    assert_eq!(map.get(&0x43).map(String::as_str), Some("c"));
    assert_eq!(map.get(&0x51).map(String::as_str), Some("β"));
}

#[test]
fn empty_extraction_is_not_reported_as_faithful() {
    let report = evaluate_fidelity("", "", 0);
    assert!(!report.is_faithful);
}
