#[derive(Debug, Clone)]
pub struct Rect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Rect {
    pub fn new(x0: f64, y0: f64, x1: f64, y1: f64) -> Self {
        Self {
            x0: x0.min(x1),
            y0: y0.min(y1),
            x1: x0.max(x1),
            y1: y0.max(y1),
        }
    }

    pub fn width(&self) -> f64 {
        self.x1 - self.x0
    }

    pub fn height(&self) -> f64 {
        self.y1 - self.y0
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x0 <= other.x1 && self.x1 >= other.x0 && self.y0 <= other.y1 && self.y1 >= other.y0
    }
}

#[derive(Debug, Clone)]
pub struct TextSpan {
    pub text: String,
    pub bbox: Rect,
    pub font_name: String,
    pub font_size: f64,
    pub is_bold: bool,
    pub is_italic: bool,
    pub is_monospace: bool,
}

#[derive(Debug, Clone)]
pub struct LinkAnnotation {
    pub bbox: Rect,
    pub uri: String,
}

#[derive(Debug, Clone)]
pub struct ExtractedImage {
    pub id: String,
    pub bbox: Rect,
    pub width: u32,
    pub height: u32,
    pub mime_type: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct PageData {
    pub page_number: usize,
    pub width: f64,
    pub height: f64,
    pub spans: Vec<TextSpan>,
    pub links: Vec<LinkAnnotation>,
    pub images: Vec<ExtractedImage>,
}
