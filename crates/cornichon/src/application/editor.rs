//! [`TextEditor`]: a message box with a real cursor, word motions,
//! multi-line text and `:shortcode:` emoji.
//!
//! Like the menus, it is driven by [`TextEditor::update`], which is total:
//! every key produces an [`EditorAction`] and nothing returns an error.
//!
//! | Key | Does |
//! | --- | --- |
//! | `Enter` | [`EditorAction::Submit`] with the trimmed text |
//! | `Alt+Enter`, `Shift+Enter`, `Ctrl+J` | new line |
//! | `Esc` | [`EditorAction::Cancel`] |
//! | `←` `→`, `Home` `End`, `Ctrl+A` `Ctrl+E` | move |
//! | `Alt/Ctrl+←→`, `Alt+B` `Alt+F` | move by word |
//! | `Backspace` `Delete` | delete a character |
//! | `Ctrl+W`, `Alt/Ctrl+Backspace` | delete the word before the cursor |
//! | `Ctrl+U` | clear |
//!
//! ```
//! use cornichon::application::editor::{EditorAction, TextEditor};
//! use cornichon::ports::{KeyCode, KeyEvent, KeyModifiers};
//!
//! let mut editor = TextEditor::default();
//! for c in "ship it :rocket:".chars() {
//!     editor.update(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
//! }
//! let sent = editor.update(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
//! assert_eq!(sent, EditorAction::Submit("ship it 🚀".to_string()));
//! ```

use unicode_width::UnicodeWidthChar;

use crate::domain::emoji::shortcode;
use crate::ports::{KeyCode, KeyEvent, KeyModifiers};

/// What an editor did with a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorAction {
    /// The key meant nothing here.
    None,
    /// The text or the cursor changed.
    Changed,
    /// Enter on non-blank text: here it is, trimmed. The editor is empty
    /// again.
    Submit(String),
    /// Esc: the user wants out.
    Cancel,
}

/// A multi-line text editor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextEditor {
    text: String,
    /// A byte offset into `text`, always on a character boundary.
    cursor: usize,
}

impl TextEditor {
    /// The text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The cursor, as a byte offset into [`text`](Self::text).
    pub const fn cursor(&self) -> usize {
        self.cursor
    }

    /// Whether there is nothing but whitespace.
    pub fn is_blank(&self) -> bool {
        self.text.trim().is_empty()
    }

    /// Hand the text over, trimmed, and start again.
    pub fn take(&mut self) -> String {
        self.cursor = 0;
        std::mem::take(&mut self.text).trim().to_string()
    }

    /// Replace everything, with the cursor at the end.
    pub fn set(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor = self.text.len();
    }

    /// Empty it.
    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
    }

    fn before(&self) -> &str {
        self.text.get(..self.cursor).unwrap_or_default()
    }

    fn after(&self) -> &str {
        self.text.get(self.cursor..).unwrap_or_default()
    }

    /// Insert a character at the cursor. Closing a `:shortcode:` replaces
    /// it with its emoji.
    pub fn insert(&mut self, ch: char) {
        self.text.insert(self.cursor, ch);
        self.cursor += ch.len_utf8();
        if ch == ':' {
            self.expand_shortcode();
        }
    }

    /// Insert a run of text, as from a paste. Carriage returns become
    /// line breaks.
    pub fn insert_str(&mut self, text: &str) {
        for ch in text.chars() {
            self.insert(if ch == '\r' { '\n' } else { ch });
        }
    }

    fn expand_shortcode(&mut self) {
        let Some(inner) = self.before().strip_suffix(':') else {
            return;
        };
        let Some(open) = inner.rfind(':') else {
            return;
        };
        let name = inner.get(open + 1..).unwrap_or_default();
        if name.is_empty() || name.contains(char::is_whitespace) {
            return;
        }
        if let Some(emoji) = shortcode(name) {
            self.text.replace_range(open..self.cursor, emoji);
            self.cursor = open + emoji.len();
        }
    }

    fn prev_boundary(&self) -> usize {
        self.before()
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i)
    }

    fn next_boundary(&self) -> usize {
        self.after()
            .chars()
            .next()
            .map_or(self.cursor, |c| self.cursor + c.len_utf8())
    }

    /// Delete the character before the cursor.
    pub fn backspace(&mut self) {
        let start = self.prev_boundary();
        self.text.replace_range(start..self.cursor, "");
        self.cursor = start;
    }

    /// Delete the character after the cursor.
    pub fn delete(&mut self) {
        let end = self.next_boundary();
        self.text.replace_range(self.cursor..end, "");
    }

    /// One character left.
    pub fn left(&mut self) {
        self.cursor = self.prev_boundary();
    }

    /// One character right.
    pub fn right(&mut self) {
        self.cursor = self.next_boundary();
    }

    /// To the start of the current line.
    pub fn home(&mut self) {
        self.cursor = self.before().rfind('\n').map_or(0, |i| i + 1);
    }

    /// To the end of the current line.
    pub fn end(&mut self) {
        self.cursor = self
            .after()
            .find('\n')
            .map_or(self.text.len(), |i| self.cursor + i);
    }

    fn word_start(&self) -> usize {
        let trimmed = self.before().trim_end();
        trimmed
            .char_indices()
            .rev()
            .find(|(_, c)| c.is_whitespace())
            .map_or(0, |(i, c)| i + c.len_utf8())
    }

    /// To the start of the word before the cursor.
    pub fn word_left(&mut self) {
        self.cursor = self.word_start();
    }

    /// To the end of the word after the cursor.
    pub fn word_right(&mut self) {
        let after = self.after();
        let rest = after.trim_start();
        let skipped = after.len() - rest.len();
        let word = rest.find(char::is_whitespace).unwrap_or(rest.len());
        self.cursor += skipped + word;
    }

    /// Delete the word before the cursor, the way a shell's `Ctrl+W` does.
    pub fn delete_word(&mut self) {
        let start = self.word_start();
        self.text.replace_range(start..self.cursor, "");
        self.cursor = start;
    }

    /// Apply a key.
    pub fn update(&mut self, key: KeyEvent) -> EditorAction {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        match key.code {
            KeyCode::Enter if alt || shift => self.insert('\n'),
            KeyCode::Char('j') if ctrl => self.insert('\n'),
            KeyCode::Enter if self.is_blank() => return EditorAction::None,
            KeyCode::Enter => return EditorAction::Submit(self.take()),
            KeyCode::Esc => return EditorAction::Cancel,
            KeyCode::Backspace if alt || ctrl => self.delete_word(),
            KeyCode::Char('w') if ctrl => self.delete_word(),
            KeyCode::Backspace => self.backspace(),
            KeyCode::Delete => self.delete(),
            KeyCode::Left if alt || ctrl => self.word_left(),
            KeyCode::Char('b') if alt => self.word_left(),
            KeyCode::Right if alt || ctrl => self.word_right(),
            KeyCode::Char('f') if alt => self.word_right(),
            KeyCode::Left => self.left(),
            KeyCode::Right => self.right(),
            KeyCode::Home => self.home(),
            KeyCode::Char('a') if ctrl => self.home(),
            KeyCode::End => self.end(),
            KeyCode::Char('e') if ctrl => self.end(),
            KeyCode::Char('u') if ctrl => self.clear(),
            KeyCode::Char(c) if !ctrl && !alt => self.insert(c),
            _ => return EditorAction::None,
        }
        EditorAction::Changed
    }

    /// The text broken into rows of at most `width` cells, by character,
    /// and the `(row, column)` the cursor sits at.
    pub fn layout(&self, width: usize) -> (Vec<String>, (usize, usize)) {
        let width = width.max(1);
        let mut rows: Vec<String> = vec![String::new()];
        let mut used = 0;
        let mut cursor = None;
        for (i, ch) in self.text.char_indices() {
            if ch == '\n' {
                if i == self.cursor {
                    cursor = Some((rows.len() - 1, used));
                }
                rows.push(String::new());
                used = 0;
                continue;
            }
            let w = ch.width().unwrap_or(0);
            if used + w > width {
                rows.push(String::new());
                used = 0;
            }
            if i == self.cursor {
                cursor = Some((rows.len() - 1, used));
            }
            if let Some(row) = rows.last_mut() {
                row.push(ch);
            }
            used += w;
        }
        let cursor = cursor.unwrap_or_else(|| {
            if used >= width {
                rows.push(String::new());
                (rows.len() - 1, 0)
            } else {
                (rows.len() - 1, used)
            }
        });
        (rows, cursor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(text: &str) -> TextEditor {
        let mut editor = TextEditor::default();
        for ch in text.chars() {
            editor.insert(ch);
        }
        editor
    }

    fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    #[test]
    fn shortcodes_expand_when_closed() {
        assert_eq!(typed("ship it :rocket:").text(), "ship it 🚀");
        assert_eq!(typed(":+1: ok").text(), "👍 ok");
    }

    #[test]
    fn unknown_shortcodes_and_times_are_left_alone() {
        assert_eq!(typed("at 10:30: meet").text(), "at 10:30: meet");
        assert_eq!(typed(":nope:").text(), ":nope:");
    }

    #[test]
    fn the_cursor_edits_in_the_middle() {
        let mut editor = typed("helo");
        editor.left();
        editor.insert('l');
        assert_eq!(editor.text(), "hello");
        editor.home();
        editor.delete();
        assert_eq!(editor.text(), "ello");
    }

    #[test]
    fn backspace_removes_whole_characters() {
        let mut editor = typed("hi 🐍");
        editor.backspace();
        assert_eq!(editor.text(), "hi ");
        let mut empty = TextEditor::default();
        empty.backspace();
        empty.delete();
        empty.left();
        empty.right();
        assert_eq!(empty, TextEditor::default());
    }

    #[test]
    fn word_motions_and_deletion() {
        let mut editor = typed("one two  three");
        editor.delete_word();
        assert_eq!(editor.text(), "one two  ");
        editor.word_left();
        assert_eq!(editor.cursor(), 4);
        editor.word_right();
        assert_eq!(editor.cursor(), 7);
    }

    #[test]
    fn home_and_end_stay_on_their_line() {
        let mut editor = typed("first\nsecond");
        editor.home();
        assert_eq!(editor.cursor(), 6);
        editor.end();
        assert_eq!(editor.cursor(), 12);
    }

    #[test]
    fn layout_wraps_and_places_the_cursor() {
        assert_eq!(
            typed("abcdef").layout(4),
            (vec!["abcd".into(), "ef".into()], (1, 2))
        );
        assert_eq!(
            typed("abcd").layout(4),
            (vec!["abcd".into(), String::new()], (1, 0))
        );
        let mut editor = typed("ab\nc");
        assert_eq!(editor.layout(10), (vec!["ab".into(), "c".into()], (1, 1)));
        editor.home();
        editor.left();
        assert_eq!(editor.layout(10).1, (0, 2));
    }

    #[test]
    fn update_sends_breaks_and_cancels() {
        let mut editor = TextEditor::default();
        assert_eq!(
            editor.update(key(KeyCode::Enter, KeyModifiers::NONE)),
            EditorAction::None
        );
        editor.update(key(KeyCode::Char('a'), KeyModifiers::NONE));
        editor.update(key(KeyCode::Enter, KeyModifiers::ALT));
        editor.update(key(KeyCode::Char('b'), KeyModifiers::NONE));
        assert_eq!(
            editor.update(key(KeyCode::Enter, KeyModifiers::NONE)),
            EditorAction::Submit("a\nb".into())
        );
        assert!(editor.is_blank());
        assert_eq!(
            editor.update(key(KeyCode::Esc, KeyModifiers::NONE)),
            EditorAction::Cancel
        );
    }

    #[test]
    fn printable_keys_are_text_even_the_ones_menus_use() {
        let mut editor = TextEditor::default();
        for c in "q?/r".chars() {
            assert_eq!(
                editor.update(key(KeyCode::Char(c), KeyModifiers::NONE)),
                EditorAction::Changed
            );
        }
        assert_eq!(editor.text(), "q?/r");
        editor.update(key(KeyCode::Char('u'), KeyModifiers::CONTROL));
        assert!(editor.is_blank());
    }

    #[test]
    fn pasted_returns_become_line_breaks() {
        let mut editor = TextEditor::default();
        editor.insert_str("a\rb");
        assert_eq!(editor.text(), "a\nb");
    }
}
