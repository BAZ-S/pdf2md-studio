use crate::model::Inline;
use crate::raw::{LinkAnnotation, TextSpan};

pub fn build_inlines_from_spans(spans: &[TextSpan], links: &[LinkAnnotation]) -> Vec<Inline> {
    if spans.is_empty() {
        return Vec::new();
    }

    let mut inlines: Vec<Inline> = Vec::new();

    for span in spans {
        if span.text.is_empty() {
            continue;
        }

        // Check if span is covered by a link annotation
        let link_url = links.iter().find(|l| l.bbox.intersects(&span.bbox)).map(|l| l.uri.clone());

        let base_inline = if span.is_bold && span.is_italic {
            Inline::BoldItalic(vec![Inline::Text(span.text.clone())])
        } else if span.is_bold {
            Inline::Bold(vec![Inline::Text(span.text.clone())])
        } else if span.is_italic {
            Inline::Italic(vec![Inline::Text(span.text.clone())])
        } else if span.is_monospace {
            Inline::Code(span.text.clone())
        } else {
            Inline::Text(span.text.clone())
        };

        let final_inline = if let Some(url) = link_url {
            Inline::Link {
                text: vec![base_inline],
                url,
            }
        } else {
            base_inline
        };

        inlines.push(final_inline);
    }

    merge_adjacent_inlines(inlines)
}

pub fn merge_adjacent_inlines(inlines: Vec<Inline>) -> Vec<Inline> {
    let mut merged: Vec<Inline> = Vec::new();

    for inline in inlines {
        if let Some(last) = merged.last_mut() {
            match (last, &inline) {
                (Inline::Text(t1), Inline::Text(t2)) => {
                    t1.push_str(t2);
                    continue;
                }
                (Inline::Bold(sub1), Inline::Bold(sub2)) => {
                    sub1.extend(sub2.clone());
                    continue;
                }
                (Inline::Italic(sub1), Inline::Italic(sub2)) => {
                    sub1.extend(sub2.clone());
                    continue;
                }
                (Inline::BoldItalic(sub1), Inline::BoldItalic(sub2)) => {
                    sub1.extend(sub2.clone());
                    continue;
                }
                _ => {}
            }
        }
        merged.push(inline);
    }

    merged
}
