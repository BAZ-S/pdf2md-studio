use crate::model::Inline;

pub fn dehyphenate_and_join(line1: &str, line2: &str) -> String {
    let t1 = line1.trim_end();
    let t2 = line2.trim_start();

    if t1.is_empty() {
        return t2.to_string();
    }
    if t2.is_empty() {
        return t1.to_string();
    }

    // Check for soft hyphen at end of line 1
    if t1.ends_with('\u{00AD}') {
        let prefix = t1.trim_end_matches('\u{00AD}');
        return format!("{}{}", prefix, t2);
    }

    // Check for standard hyphen or dash at end of line 1
    if t1.ends_with('-') || t1.ends_with('–') || t1.ends_with('—') {
        let prefix = t1.trim_end_matches(['-', '–', '—']);
        
        let first_char_next = t2.chars().next().unwrap_or(' ');
        let last_char_prev = prefix.chars().last().unwrap_or(' ');

        if first_char_next.is_lowercase() && last_char_prev.is_alphabetic() {
            return format!("{}{}", prefix, t2);
        }

        if first_char_next.is_alphabetic() && last_char_prev.is_alphabetic() {
            if first_char_next.is_uppercase() {
                return format!("{}-{}", prefix, t2);
            } else {
                return format!("{}{}", prefix, t2);
            }
        }

        return format!("{}- {}", prefix, t2);
    }

    format!("{} {}", t1, t2)
}

pub fn can_join_cross_page_paragraphs(prev_text: &str, next_text: &str) -> bool {
    let p = prev_text.trim();
    let n = next_text.trim();

    if p.is_empty() || n.is_empty() {
        return false;
    }

    let last_char = p.chars().last().unwrap_or('.');
    // If previous paragraph ends without sentence-ending punctuation,
    // it was broken across the page boundary
    if !['.', '!', '?', ':'].contains(&last_char) {
        return true;
    }

    false
}

pub fn merge_inlines_with_dehyphenation(inlines1: Vec<Inline>, inlines2: Vec<Inline>) -> Vec<Inline> {
    if inlines1.is_empty() {
        return inlines2;
    }
    if inlines2.is_empty() {
        return inlines1;
    }

    let mut result = inlines1;
    let mut rest = inlines2;

    if let (Some(Inline::Text(t1)), Some(Inline::Text(t2))) = (result.last_mut(), rest.first_mut()) {
        let joined = dehyphenate_and_join(t1, t2);
        *t1 = joined;
        rest.remove(0);
    } else if let (Some(Inline::Text(t1)), false) = (result.last_mut(), rest.is_empty()) {
        if !t1.ends_with(' ') {
            t1.push(' ');
        }
    } else {
        result.push(Inline::SoftBreak);
    }

    result.extend(rest);
    result
}
