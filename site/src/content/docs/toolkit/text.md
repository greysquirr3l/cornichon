---
title: "Toolkit · Text"
description: "Rich text from HTML, a multi-line TextEditor, and :shortcode: emoji."
sidebar:
  group: Toolkit
  order: 5
---

## Rich text

`domain::rich::parse` turns HTML — or plain text, with its URLs marked —
into lines of segments carrying `Marks`: bold, italic, underline, strike,
code, link, mention. It understands the subset chat services and mail send:
paragraphs, breaks, emphasis, links, `<pre>` and `<code>`, quotes, lists,
images (as `[image]` or their alt text) and Teams' `<at>` mentions and
`<emoji alt>` tags.

`rich::wrap` breaks a line to a width in cells and keeps the marks: a link
that wraps is still a link on the next row. Code keeps its spacing and wraps
by character.

To draw, `adapters::ratatui::rich::styled_rows` wraps and styles in one step,
adding quote bars and bullets, filling code blocks solid, and reporting the
links on each row:

```rust
use cornichon::adapters::ratatui::rich::styled_rows;
use cornichon::domain::rich::parse;

for line in parse(html, true) {
    for row in styled_rows(&line, width, &palette, palette.text, bg) {
        // row.spans, row.width, row.links
    }
}
```

## TextEditor

A multi-line editor with a real cursor. Like the menus, `update(KeyEvent)` is
total and returns what happened:

| Result | When |
| --- | --- |
| `EditorAction::Submit(text)` | Enter on non-blank text; the editor empties |
| `EditorAction::Cancel` | Esc |
| `EditorAction::Changed` | the text or cursor moved |
| `EditorAction::None` | the key meant nothing here |

It supports Alt/Shift+Enter and Ctrl+J for new lines, word motion and deletion,
Home/End and Ctrl+A/E, Ctrl+U to clear, and `insert_str` for pastes. Every
printable key is text, including the ones menus use, so typing `q` writes `q`.

`EditorView` draws it, scrolled so the cursor's row is visible, with a
placeholder when empty; `cursor(area)` says where to put the terminal cursor
and `rows_needed` sizes a growing compose box.

## Emoji

Closing a `:shortcode:` in the editor swaps in its emoji: `:rocket:` becomes
🚀. `domain::emoji::SHORTCODES` lists them; each is a single two-cell
character, so the cursor and the terminal always agree.
