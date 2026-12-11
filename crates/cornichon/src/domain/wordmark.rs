//! A block-letter font for wordmarks — the big logo on a splash screen.
//!
//! The face is ANSI Shadow: full blocks for the letterform and box-drawing
//! characters for its shadow, six rows tall. A–Z, 0–9, space and a little
//! punctuation are covered; anything else renders as a space, so any text
//! can be set without failing.
//!
//! ```
//! use cornichon::domain::wordmark::{Wordmark, HEIGHT};
//!
//! let mark = Wordmark::new("hi");
//! assert_eq!(mark.rows().len(), HEIGHT);
//! assert!(mark.width() > 0);
//! ```

use unicode_width::UnicodeWidthStr;

/// Rows in every glyph.
pub const HEIGHT: usize = 6;

type Glyph = [&'static str; HEIGHT];

/// The glyph for a character, upper-cased. Unknown characters are a
/// three-cell space.
#[expect(
    clippy::too_many_lines,
    reason = "a font table reads best as one table"
)]
const fn glyph(ch: char) -> Glyph {
    match ch.to_ascii_uppercase() {
        'A' => [
            " █████╗ ",
            "██╔══██╗",
            "███████║",
            "██╔══██║",
            "██║  ██║",
            "╚═╝  ╚═╝",
        ],
        'B' => [
            "██████╗ ",
            "██╔══██╗",
            "██████╔╝",
            "██╔══██╗",
            "██████╔╝",
            "╚═════╝ ",
        ],
        'C' => [
            " ██████╗",
            "██╔════╝",
            "██║     ",
            "██║     ",
            "╚██████╗",
            " ╚═════╝",
        ],
        'D' => [
            "██████╗ ",
            "██╔══██╗",
            "██║  ██║",
            "██║  ██║",
            "██████╔╝",
            "╚═════╝ ",
        ],
        'E' => [
            "███████╗",
            "██╔════╝",
            "█████╗  ",
            "██╔══╝  ",
            "███████╗",
            "╚══════╝",
        ],
        'F' => [
            "███████╗",
            "██╔════╝",
            "█████╗  ",
            "██╔══╝  ",
            "██║     ",
            "╚═╝     ",
        ],
        'G' => [
            " ██████╗ ",
            "██╔════╝ ",
            "██║  ███╗",
            "██║   ██║",
            "╚██████╔╝",
            " ╚═════╝ ",
        ],
        'H' => [
            "██╗  ██╗",
            "██║  ██║",
            "███████║",
            "██╔══██║",
            "██║  ██║",
            "╚═╝  ╚═╝",
        ],
        'I' => ["██╗", "██║", "██║", "██║", "██║", "╚═╝"],
        'J' => [
            "     ██╗",
            "     ██║",
            "     ██║",
            "██   ██║",
            "╚█████╔╝",
            " ╚════╝ ",
        ],
        'K' => [
            "██╗  ██╗",
            "██║ ██╔╝",
            "█████╔╝ ",
            "██╔═██╗ ",
            "██║  ██╗",
            "╚═╝  ╚═╝",
        ],
        'L' => [
            "██╗     ",
            "██║     ",
            "██║     ",
            "██║     ",
            "███████╗",
            "╚══════╝",
        ],
        'M' => [
            "███╗   ███╗",
            "████╗ ████║",
            "██╔████╔██║",
            "██║╚██╔╝██║",
            "██║ ╚═╝ ██║",
            "╚═╝     ╚═╝",
        ],
        'N' => [
            "███╗   ██╗",
            "████╗  ██║",
            "██╔██╗ ██║",
            "██║╚██╗██║",
            "██║ ╚████║",
            "╚═╝  ╚═══╝",
        ],
        'O' => [
            " ██████╗ ",
            "██╔═══██╗",
            "██║   ██║",
            "██║   ██║",
            "╚██████╔╝",
            " ╚═════╝ ",
        ],
        'P' => [
            "██████╗ ",
            "██╔══██╗",
            "██████╔╝",
            "██╔═══╝ ",
            "██║     ",
            "╚═╝     ",
        ],
        'Q' => [
            " ██████╗ ",
            "██╔═══██╗",
            "██║   ██║",
            "██║▄▄ ██║",
            "╚██████╔╝",
            " ╚══▀▀═╝ ",
        ],
        'R' => [
            "██████╗ ",
            "██╔══██╗",
            "██████╔╝",
            "██╔══██╗",
            "██║  ██║",
            "╚═╝  ╚═╝",
        ],
        // ANSI Shadow draws 5 and S alike.
        'S' | '5' => [
            "███████╗",
            "██╔════╝",
            "███████╗",
            "╚════██║",
            "███████║",
            "╚══════╝",
        ],
        'T' => [
            "████████╗",
            "╚══██╔══╝",
            "   ██║   ",
            "   ██║   ",
            "   ██║   ",
            "   ╚═╝   ",
        ],
        'U' => [
            "██╗   ██╗",
            "██║   ██║",
            "██║   ██║",
            "██║   ██║",
            "╚██████╔╝",
            " ╚═════╝ ",
        ],
        'V' => [
            "██╗   ██╗",
            "██║   ██║",
            "██║   ██║",
            "╚██╗ ██╔╝",
            " ╚████╔╝ ",
            "  ╚═══╝  ",
        ],
        'W' => [
            "██╗    ██╗",
            "██║    ██║",
            "██║ █╗ ██║",
            "██║███╗██║",
            "╚███╔███╔╝",
            " ╚══╝╚══╝ ",
        ],
        'X' => [
            "██╗  ██╗",
            "╚██╗██╔╝",
            " ╚███╔╝ ",
            " ██╔██╗ ",
            "██╔╝ ██╗",
            "╚═╝  ╚═╝",
        ],
        'Y' => [
            "██╗   ██╗",
            "╚██╗ ██╔╝",
            " ╚████╔╝ ",
            "  ╚██╔╝  ",
            "   ██║   ",
            "   ╚═╝   ",
        ],
        'Z' => [
            "███████╗",
            "╚══███╔╝",
            "  ███╔╝ ",
            " ███╔╝  ",
            "███████╗",
            "╚══════╝",
        ],
        '0' => [
            " ██████╗ ",
            "██╔═████╗",
            "██║██╔██║",
            "████╔╝██║",
            "╚██████╔╝",
            " ╚═════╝ ",
        ],
        '1' => [" ██╗", "███║", "╚██║", " ██║", " ██║", " ╚═╝"],
        '2' => [
            "██████╗ ",
            "╚════██╗",
            " █████╔╝",
            "██╔═══╝ ",
            "███████╗",
            "╚══════╝",
        ],
        '3' => [
            "██████╗ ",
            "╚════██╗",
            " █████╔╝",
            " ╚═══██╗",
            "██████╔╝",
            "╚═════╝ ",
        ],
        '4' => [
            "██╗  ██╗",
            "██║  ██║",
            "███████║",
            "╚════██║",
            "     ██║",
            "     ╚═╝",
        ],
        '6' => [
            " ██████╗ ",
            "██╔════╝ ",
            "███████╗ ",
            "██╔═══██╗",
            "╚██████╔╝",
            " ╚═════╝ ",
        ],
        '7' => [
            "███████╗",
            "╚════██║",
            "    ██╔╝",
            "   ██╔╝ ",
            "   ██║  ",
            "   ╚═╝  ",
        ],
        '8' => [
            " █████╗ ",
            "██╔══██╗",
            "╚█████╔╝",
            "██╔══██╗",
            "╚█████╔╝",
            " ╚════╝ ",
        ],
        '9' => [
            " █████╗ ",
            "██╔══██╗",
            "╚██████║",
            " ╚═══██║",
            " █████╔╝",
            " ╚════╝ ",
        ],
        '-' => ["      ", "      ", "█████╗", "╚════╝", "      ", "      "],
        '.' => ["   ", "   ", "   ", "   ", "██╗", "╚═╝"],
        '!' => ["██╗", "██║", "██║", "╚═╝", "██╗", "╚═╝"],
        _ => ["   ", "   ", "   ", "   ", "   ", "   "],
    }
}

/// Text set in the block font.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wordmark {
    rows: Vec<String>,
}

impl Wordmark {
    /// Set `text` in the block font.
    pub fn new(text: &str) -> Self {
        let mut rows = vec![String::new(); HEIGHT];
        for ch in text.chars() {
            for (row, part) in rows.iter_mut().zip(glyph(ch)) {
                row.push_str(part);
            }
        }
        Self { rows }
    }

    /// The rows, top to bottom, all the same width.
    pub fn rows(&self) -> &[String] {
        &self.rows
    }

    /// Its width in cells.
    pub fn width(&self) -> usize {
        self.rows.first().map_or(0, |r| r.width())
    }

    /// Whether `symbol` is part of a letterform rather than its shadow.
    pub const fn is_face(symbol: char) -> bool {
        matches!(symbol, '█' | '▄' | '▀')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COVERED: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-.! ";

    #[test]
    fn every_glyph_is_rectangular() {
        for ch in COVERED.chars() {
            let rows = glyph(ch);
            let widths: Vec<usize> = rows.iter().map(|r| r.width()).collect();
            assert!(
                widths.windows(2).all(|w| w.first() == w.get(1)),
                "{ch:?} rows differ: {widths:?}"
            );
        }
    }

    #[test]
    fn a_wordmark_lines_up() {
        let mark = Wordmark::new(COVERED);
        let widths: Vec<usize> = mark.rows().iter().map(|r| r.width()).collect();
        assert!(widths.iter().all(|w| Some(w) == widths.first()));
    }

    #[test]
    fn lower_case_and_unknown_characters_are_safe() {
        assert_eq!(Wordmark::new("abc"), Wordmark::new("ABC"));
        assert_eq!(Wordmark::new("~").width(), 3);
        assert_eq!(Wordmark::new("").width(), 0);
    }

    #[test]
    fn the_original_wordmark_keeps_its_width() {
        assert_eq!(Wordmark::new("BOOMSLANG").width(), 80);
    }
}
