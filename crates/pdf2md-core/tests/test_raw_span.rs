use pdf2md_core::raw::Rect;

#[test]
fn test_rect() {
    let r = Rect::new(10.0, 20.0, 30.0, 40.0);
    assert_eq!(r.width(), 20.0);
    assert_eq!(r.height(), 20.0);
}
