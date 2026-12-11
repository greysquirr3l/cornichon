//! [`Pane`]: the frame round a region of the screen.
//!
//! A pane is a rounded, filled block. In focus, its title is painted along
//! the palette's gradient behind a `◆`; out of focus it is quiet. Pair it
//! with [`flow_border`](crate::adapters::ratatui::paint::flow_border) to
//! make the focused border flow.
//!
//! ```
//! use cornichon::adapters::ratatui::pane::Pane;
//! use cornichon::domain::palette::AURORA;
//!
//! let block = Pane::new(&AURORA, "Inbox").focused(true).phase(0.3).block();
//! # let _ = block;
//! ```

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders};

use crate::adapters::ratatui::paint::gradient_text;
use crate::domain::palette::Palette;

/// A pane frame, ready to become a [`Block`].
#[derive(Debug, Clone, Copy)]
pub struct Pane<'a> {
    palette: &'a Palette,
    title: &'a str,
    focused: bool,
    phase: f32,
}

impl<'a> Pane<'a> {
    /// A pane titled `title`.
    pub const fn new(palette: &'a Palette, title: &'a str) -> Self {
        Self {
            palette,
            title,
            focused: false,
            phase: 0.0,
        }
    }

    /// Whether it has focus.
    #[must_use]
    pub const fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Slide the title's gradient; animate it for a living title.
    #[must_use]
    pub const fn phase(mut self, phase: f32) -> Self {
        self.phase = phase;
        self
    }

    /// The block.
    pub fn block(self) -> Block<'static> {
        let palette = self.palette;
        let title = format!(" {} ", self.title.trim());
        let line = if self.focused {
            let mut spans = vec![Span::styled(" ◆", Style::default().fg(palette.accent2))];
            spans.extend(gradient_text(
                &title,
                palette,
                self.phase,
                None,
                Modifier::BOLD,
            ));
            Line::from(spans)
        } else {
            Line::from(Span::styled(title, Style::default().fg(palette.muted)))
        };
        let border = if self.focused {
            palette.accent
        } else {
            palette.line
        };
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border))
            .style(Style::default().bg(palette.panel).fg(palette.text))
            .title(line)
    }
}

#[cfg(test)]
mod tests {
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;
    use ratatui::widgets::Widget;

    use super::*;
    use crate::domain::palette::VENOM;

    fn top_row(focused: bool) -> String {
        let area = Rect::new(0, 0, 20, 3);
        let mut buf = Buffer::empty(area);
        Pane::new(&VENOM, "Chats")
            .focused(focused)
            .block()
            .render(area, &mut buf);
        (0..area.width)
            .filter_map(|x| buf.cell((x, 0)).map(|c| c.symbol().to_string()))
            .collect()
    }

    #[test]
    fn a_focused_pane_wears_a_diamond() {
        assert!(top_row(true).contains("◆ Chats"));
        assert!(!top_row(false).contains('◆'));
        assert!(top_row(false).starts_with('╭'));
    }
}
