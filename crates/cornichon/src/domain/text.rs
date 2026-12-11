//! Text measured in terminal cells rather than bytes or characters.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Cut `text` to at most `width` cells, ending in `…` when it had to be
/// cut.
///
/// ```
/// use cornichon::domain::text::truncate;
///
/// assert_eq!(truncate("hello world", 6), "hello…");
/// assert_eq!(truncate("short", 10), "short");
/// ```
pub fn truncate(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    let mut out = String::new();
    let mut used = 0;
    for ch in text.chars() {
        let w = ch.width().unwrap_or(0);
        if used + w + 1 > width {
            break;
        }
        out.push(ch);
        used += w;
    }
    if width > 0 {
        out.push('…');
    }
    out
}

/// Two cells of initials for a name: the first letters of the first two
/// words, or the first two letters of a single word, upper-cased.
///
/// ```
/// use cornichon::domain::text::initials;
///
/// assert_eq!(initials("Ada Lovelace"), "AL");
/// assert_eq!(initials("design"), "DE");
/// ```
pub fn initials(name: &str) -> String {
    let words: Vec<&str> = name
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | '/' | '-' | '_' | '.'))
        .filter(|w| w.chars().next().is_some_and(char::is_alphanumeric))
        .collect();
    let letters: String = match words.as_slice() {
        [] => "?".to_string(),
        [only] => only.chars().take(2).collect(),
        [first, second, ..] => first
            .chars()
            .take(1)
            .chain(second.chars().take(1))
            .collect(),
    };
    let mut out = String::new();
    let mut width = 0;
    for ch in letters.to_uppercase().chars() {
        let w = ch.width().unwrap_or(0);
        if width + w > 2 {
            break;
        }
        out.push(ch);
        width += w;
    }
    while width < 2 {
        out.push(' ');
        width += 1;
    }
    out
}

/// `text` padded with spaces to `width` cells, or truncated to it.
pub fn fit(text: &str, width: usize) -> String {
    let mut out = truncate(text, width);
    let used = out.width();
    out.extend(std::iter::repeat_n(' ', width.saturating_sub(used)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncation_respects_width() {
        assert_eq!(truncate("🐍🐍🐍", 4), "🐍…");
        assert!(truncate("abcdef", 3).width() <= 3);
        assert_eq!(truncate("abc", 0), "");
    }

    #[test]
    fn initials_cope_with_odd_names() {
        assert_eq!(initials("NA/MF/JKG"), "NM");
        assert_eq!(initials(""), "? ");
        assert_eq!(initials("x"), "X ");
        assert_eq!(initials("東京 大阪").width(), 2);
    }

    #[test]
    fn fitting_pads_and_cuts() {
        assert_eq!(fit("ab", 4), "ab  ");
        assert_eq!(fit("abcdef", 4), "abc…");
    }
}
