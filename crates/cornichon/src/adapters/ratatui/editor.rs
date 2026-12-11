//! [`EditorView`]: draws a [`TextEditor`], scrolled so the cursor is on
//! screen, with a placeholder when it is empty.
//!
//! The terminal cursor is the application's to place, since only the frame
//! can move it: ask [`EditorView::cursor`] where it goes.
//!
//! ```
//! use cornichon::adapters::ratatui::editor::EditorView;
//! use cornichon::application::editor::TextEditor;
//! use cornichon::domain::palette::VENOM;
//! use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
//!
//! let mut editor = TextEditor::default();
//! editor.set("hello");
//! let view = EditorView::new(&editor, &VENOM).placeholder("Say something…");
//! let area = Rect::new(0, 0, 20, 1);
//! let mut buf = Buffer::empty(area);
//! view.render(area, &mut buf);
//! assert_eq!(view.cursor(area).map(|p| p.x), Some(5));
//! ```

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::application::editor::TextEditor;
use crate::domain::palette::Palette;
use crate::domain::text::truncate;

/// Draws a [`TextEditor`].
#[derive(Debug, Clone, Copy)]
pub struct EditorView<'a> {
    editor: &'a TextEditor,
    palette: &'a Palette,
    placeholder: &'a str,
}

impl<'a> EditorView<'a> {
    /// A view of `editor`.
    pub const fn new(editor: &'a TextEditor, palette: &'a Palette) -> Self {
        Self {
            editor,
            palette,
            placeholder: "",
        }
    }

    /// Faint italic text shown while the editor is empty.
    #[must_use]
    pub const fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// How many rows the text needs at `width`, between 1 and `max`.
    pub fn rows_needed(editor: &TextEditor, width: u16, max: u16) -> u16 {
        let (rows, _) = editor.layout(usize::from(width).max(1));
        u16::try_from(rows.len())
            .unwrap_or(u16::MAX)
            .clamp(1, max.max(1))
    }

    /// The first row on screen, so the cursor's row is visible.
    fn first_row(&self, area: Rect) -> (Vec<String>, usize, (usize, usize)) {
        let (rows, cursor) = self.editor.layout(usize::from(area.width).max(1));
        let skip = (cursor.0 + 1).saturating_sub(usize::from(area.height).max(1));
        (rows, skip, cursor)
    }

    /// Where the terminal cursor belongs when the editor has focus.
    pub fn cursor(&self, area: Rect) -> Option<Position> {
        if area.width == 0 || area.height == 0 {
            return None;
        }
        let (_, skip, (row, col)) = self.first_row(area);
        let x = area.x + u16::try_from(col).ok()?;
        let y = area.y + u16::try_from(row - skip).ok()?;
        Some(Position::new(
            x.min(area.right().saturating_sub(1)),
            y.min(area.bottom().saturating_sub(1)),
        ))
    }
}

impl Widget for EditorView<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if self.editor.text().is_empty() {
            Paragraph::new(Span::styled(
                truncate(self.placeholder, usize::from(area.width)),
                Style::default()
                    .fg(self.palette.faint)
                    .add_modifier(Modifier::ITALIC),
            ))
            .render(area, buf);
            return;
        }
        let (rows, skip, _) = self.first_row(area);
        let lines: Vec<Line> = rows
            .into_iter()
            .skip(skip)
            .take(usize::from(area.height))
            .map(|row| Line::from(Span::styled(row, Style::default().fg(self.palette.text))))
            .collect();
        Paragraph::new(lines).render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::palette::VENOM;

    #[test]
    fn the_view_follows_the_cursor_down() {
        let mut editor = TextEditor::default();
        editor.set("one\ntwo\nthree");
        let area = Rect::new(2, 5, 10, 2);
        let view = EditorView::new(&editor, &VENOM);
        assert_eq!(view.cursor(area), Some(Position::new(7, 6)));
        let mut buf = Buffer::empty(Rect::new(0, 0, 20, 10));
        view.render(area, &mut buf);
        assert_eq!(
            buf.cell((2, 6)).map(|c| c.symbol().to_string()),
            Some("t".into())
        );
        assert_eq!(
            buf.cell((2, 5)).map(|c| c.symbol().to_string()),
            Some("t".into())
        );
    }

    #[test]
    fn rows_needed_is_clamped() {
        let mut editor = TextEditor::default();
        assert_eq!(EditorView::rows_needed(&editor, 10, 5), 1);
        editor.set(&"x".repeat(100));
        assert_eq!(EditorView::rows_needed(&editor, 10, 5), 5);
    }

    #[test]
    fn an_empty_area_has_no_cursor() {
        let editor = TextEditor::default();
        assert_eq!(
            EditorView::new(&editor, &VENOM).cursor(Rect::default()),
            None
        );
    }
}
