//! [`KeySheet`]: every key on one sheet, in two balanced columns of
//! keycaps, framed as a focused [`Pane`].
//!
//! It takes the same [`ShortcutsGroup`]s as
//! [`ShortcutsModal`](crate::ShortcutsModal), so an application can offer
//! both from one list.
//!
//! ```
//! use cornichon::adapters::ratatui::keysheet::KeySheet;
//! use cornichon::domain::palette::AURORA;
//! use cornichon::{ShortcutsGroup, ShortcutsItem};
//! use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
//!
//! let groups = vec![ShortcutsGroup::new(
//!     "nav",
//!     "Navigate",
//!     vec![ShortcutsItem::new("move", "↑↓"), ShortcutsItem::new("quit", "q")],
//! )];
//! let sheet = KeySheet::new(&groups, &AURORA).title("keys");
//! let area = Rect::new(0, 0, 80, sheet.height());
//! let mut buf = Buffer::empty(area);
//! sheet.render(area, &mut buf);
//! ```

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Direction, Layout, Margin, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph, Widget};
use unicode_width::UnicodeWidthStr;

use crate::adapters::ratatui::pane::Pane;
use crate::adapters::ratatui::paint::gradient_text;
use crate::application::ShortcutsGroup;
use crate::domain::palette::Palette;

/// Cells given to each key chip.
const KEY_WIDTH: usize = 12;

/// A two-column keyboard reference.
#[derive(Debug, Clone)]
pub struct KeySheet<'a> {
    groups: &'a [ShortcutsGroup],
    palette: &'a Palette,
    title: &'a str,
    footer: Option<Line<'a>>,
    phase: f32,
}

impl<'a> KeySheet<'a> {
    /// A sheet of `groups`.
    pub const fn new(groups: &'a [ShortcutsGroup], palette: &'a Palette) -> Self {
        Self {
            groups,
            palette,
            title: "keys",
            footer: None,
            phase: 0.0,
        }
    }

    /// The pane title.
    #[must_use]
    pub const fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }

    /// A line across the bottom, under both columns.
    #[must_use]
    pub fn footer(mut self, footer: Line<'a>) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Slide the title's gradient.
    #[must_use]
    pub const fn phase(mut self, phase: f32) -> Self {
        self.phase = phase;
        self
    }

    /// One group's lines: a gradient heading, keycaps, and a blank line.
    fn section(&self, group: &ShortcutsGroup) -> Vec<Line<'static>> {
        let palette = self.palette;
        let mut lines = vec![Line::from(gradient_text(
            &group.label,
            palette,
            0.0,
            None,
            Modifier::BOLD,
        ))];
        for item in &group.items {
            let key = format!(" {} ", item.keys);
            let pad = KEY_WIDTH.saturating_sub(key.width());
            lines.push(Line::from(vec![
                Span::styled(
                    key,
                    Style::default()
                        .fg(palette.text)
                        .bg(palette.raised)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(" ".repeat(pad + 1)),
                Span::styled(item.action.clone(), Style::default().fg(palette.muted)),
            ]));
        }
        lines.push(Line::default());
        lines
    }

    /// The groups split into two columns of roughly equal height.
    fn columns(&self) -> (Vec<Line<'static>>, Vec<Line<'static>>) {
        let mut left = Vec::new();
        let mut right = Vec::new();
        for group in self.groups {
            let section = self.section(group);
            if left.len() <= right.len() {
                left.extend(section);
            } else {
                right.extend(section);
            }
        }
        (left, right)
    }

    /// The height the sheet needs, borders included.
    pub fn height(&self) -> u16 {
        let (left, right) = self.columns();
        let body = left.len().max(right.len());
        let footer = usize::from(self.footer.is_some());
        u16::try_from(body + footer + 4).unwrap_or(u16::MAX)
    }
}

impl Widget for &KeySheet<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Clear.render(area, buf);
        let block = Pane::new(self.palette, self.title)
            .focused(true)
            .phase(self.phase)
            .block()
            .title_bottom(
                Line::from(Span::styled(
                    " any key closes ",
                    Style::default().fg(self.palette.faint),
                ))
                .centered(),
            );
        let inner = block.inner(area).inner(Margin {
            horizontal: 2,
            vertical: 1,
        });
        block.render(area, buf);

        let footer_height = u16::from(self.footer.is_some());
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(footer_height)])
            .split(inner);
        let (left, right) = self.columns();
        if let Some(body) = rows.first() {
            let halves = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                .split(*body);
            if let Some(column) = halves.first() {
                Paragraph::new(left).render(*column, buf);
            }
            if let Some(column) = halves.get(1) {
                Paragraph::new(right).render(*column, buf);
            }
        }
        if let (Some(footer), Some(row)) = (&self.footer, rows.get(1)) {
            Paragraph::new(footer.clone()).render(*row, buf);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::ShortcutsItem;
    use crate::domain::palette::VENOM;

    fn groups() -> Vec<ShortcutsGroup> {
        (0..4)
            .map(|g| {
                ShortcutsGroup::new(
                    format!("g{g}"),
                    format!("Group {g}"),
                    (0..=g)
                        .map(|i| ShortcutsItem::new(format!("action {g}.{i}"), format!("k{i}")))
                        .collect(),
                )
            })
            .collect()
    }

    #[test]
    fn columns_are_balanced_and_everything_is_drawn() {
        let groups = groups();
        let sheet = KeySheet::new(&groups, &VENOM).footer(Line::from("footer"));
        let (left, right) = sheet.columns();
        assert!(left.len().abs_diff(right.len()) <= 3);

        let area = Rect::new(0, 0, 90, sheet.height());
        let mut buf = Buffer::empty(area);
        sheet.render(area, &mut buf);
        let text: String = (0..area.height)
            .flat_map(|y| (0..area.width).map(move |x| (x, y)))
            .filter_map(|p| buf.cell(p).map(|c| c.symbol().to_string()))
            .collect();
        for g in 0..4 {
            assert!(text.contains(&format!("action {g}.0")), "missing group {g}");
        }
        assert!(text.contains("footer"));
        assert!(text.contains("any key closes"));
    }
}
