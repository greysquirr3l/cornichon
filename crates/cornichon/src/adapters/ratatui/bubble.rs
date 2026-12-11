//! [`Bubble`]: a chat bubble — rows of content on a tinted fill, sitting
//! on the left or the right of a pane, with rounded caps in the cozy
//! density.
//!
//! The caps are quadrant blocks (`▗▄▄▖` over `▝▀▀▘`) in the fill colour,
//! which read as rounded corners at terminal resolution.
//!
//! ```
//! use cornichon::adapters::ratatui::bubble::{Bubble, BubbleRow, Side};
//! use cornichon::domain::motion::Density;
//! use ratatui::style::Color;
//!
//! let fill = Color::Rgb(40, 60, 50);
//! let lines = Bubble::new(Side::Right, 40, fill)
//!     .row(BubbleRow::text("on my way", Color::White, fill))
//!     .density(Density::Cozy)
//!     .lines();
//! assert_eq!(lines.len(), 3);
//! ```

use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::domain::motion::Density;

/// Which side of the pane a bubble sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    /// Other people, by convention.
    Left,
    /// The user, by convention.
    Right,
}

/// One row of bubble content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BubbleRow {
    /// The content, styled — backgrounds included.
    pub spans: Vec<Span<'static>>,
    /// Its width in cells.
    pub width: usize,
    /// The fill behind it, which may differ from the bubble's — a
    /// highlighted message, say.
    pub bg: Color,
}

impl BubbleRow {
    /// A row from spans, measuring them.
    pub fn new(spans: Vec<Span<'static>>, bg: Color) -> Self {
        let width = spans.iter().map(|s| s.content.width()).sum();
        Self { spans, width, bg }
    }

    /// A row of plain text.
    pub fn text(text: impl Into<String>, fg: Color, bg: Color) -> Self {
        Self::new(
            vec![Span::styled(text.into(), Style::default().fg(fg).bg(bg))],
            bg,
        )
    }
}

/// A bubble, built and then laid out into lines.
#[derive(Debug, Clone)]
pub struct Bubble {
    side: Side,
    pane_width: usize,
    fill: Color,
    rows: Vec<BubbleRow>,
    density: Density,
    inset: usize,
}

impl Bubble {
    /// An empty bubble on `side` of a pane `pane_width` cells wide.
    pub const fn new(side: Side, pane_width: usize, fill: Color) -> Self {
        Self {
            side,
            pane_width,
            fill,
            rows: Vec::new(),
            density: Density::Cozy,
            inset: 0,
        }
    }

    /// Add a row.
    #[must_use]
    pub fn row(mut self, row: BubbleRow) -> Self {
        self.rows.push(row);
        self
    }

    /// Add rows.
    #[must_use]
    pub fn rows(mut self, rows: impl IntoIterator<Item = BubbleRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// Cozy bubbles get rounded caps; compact ones do not.
    #[must_use]
    pub const fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Cells to leave on the bubble's own side — room for an avatar.
    #[must_use]
    pub const fn inset(mut self, inset: usize) -> Self {
        self.inset = inset;
        self
    }

    /// The widest content a bubble on `side` of a `pane_width` pane can
    /// hold, with `inset` cells kept free: about four fifths of the pane.
    /// Wrap content to this before adding it.
    pub fn content_width(pane_width: usize, inset: usize) -> usize {
        let room = pane_width.saturating_sub(inset + 1);
        (pane_width * 4 / 5)
            .max(16)
            .min(room)
            .saturating_sub(2)
            .max(1)
    }

    /// Lay the bubble out as lines `pane_width` cells wide at most.
    pub fn lines(self) -> Vec<Line<'static>> {
        let inner = self.rows.iter().map(|r| r.width).max().unwrap_or(1).max(1);
        let outer = inner + 2;
        let left = match self.side {
            Side::Left => self.inset,
            Side::Right => self.pane_width.saturating_sub(outer + 1 + self.inset),
        };
        let cap = |top: bool, color: Color| {
            let (l, mid, r) = if top {
                ("▗", "▄", "▖")
            } else {
                ("▝", "▀", "▘")
            };
            Line::from(vec![
                Span::raw(" ".repeat(left)),
                Span::styled(
                    format!("{l}{}{r}", mid.repeat(outer.saturating_sub(2))),
                    Style::default().fg(color),
                ),
            ])
        };

        let cozy = self.density == Density::Cozy;
        let mut lines = Vec::with_capacity(self.rows.len() + 2);
        if cozy {
            lines.push(cap(true, self.rows.first().map_or(self.fill, |r| r.bg)));
        }
        for row in self.rows {
            let mut spans = vec![
                Span::raw(" ".repeat(left)),
                Span::styled(" ", Style::default().bg(row.bg)),
            ];
            spans.extend(row.spans);
            spans.push(Span::styled(
                " ".repeat(inner.saturating_sub(row.width) + 1),
                Style::default().bg(row.bg),
            ));
            lines.push(Line::from(spans));
        }
        if cozy {
            lines.push(cap(false, self.fill));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bubble(side: Side, texts: &[&str], pane: usize) -> Vec<String> {
        let fill = Color::Rgb(1, 2, 3);
        Bubble::new(side, pane, fill)
            .inset(if side == Side::Left { 6 } else { 0 })
            .rows(
                texts
                    .iter()
                    .map(|t| BubbleRow::text(*t, Color::White, fill)),
            )
            .lines()
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn left_bubbles_sit_after_their_inset() {
        let rows = bubble(Side::Left, &["hello"], 40);
        assert_eq!(rows.get(1).map(String::as_str), Some("       hello "));
        assert!(
            rows.first()
                .is_some_and(|r| r.trim_start().starts_with('▗'))
        );
        assert!(rows.last().is_some_and(|r| r.trim_end().ends_with('▘')));
    }

    #[test]
    fn right_bubbles_end_one_cell_from_the_edge() {
        let rows = bubble(Side::Right, &["hi", "there"], 30);
        for row in &rows {
            assert_eq!(row.width(), 29, "{row:?}");
        }
    }

    #[test]
    fn compact_bubbles_have_no_caps() {
        let fill = Color::Rgb(1, 2, 3);
        let lines = Bubble::new(Side::Left, 30, fill)
            .density(Density::Compact)
            .row(BubbleRow::text("x", Color::White, fill))
            .lines();
        assert_eq!(lines.len(), 1);
    }

    #[test]
    fn content_width_leaves_room() {
        assert_eq!(Bubble::content_width(100, 6), 78);
        assert!(Bubble::content_width(10, 6) >= 1);
        assert!(Bubble::content_width(0, 0) >= 1);
    }
}
