//! Styling [`rich`](crate::domain::rich) text with a [`Palette`].
//!
//! [`mark_style`] turns [`Marks`] into a style; [`styled_rows`] wraps a
//! [`RichLine`] to a width and styles every row, adding quote bars and
//! bullets and filling code blocks solid.
//!
//! ```
//! use cornichon::adapters::ratatui::rich::styled_rows;
//! use cornichon::domain::{palette::VENOM, rich::parse};
//!
//! let lines = parse("<p>see <a href=\"https://example.com\">the docs</a></p>", true);
//! let rows: Vec<_> = lines
//!     .iter()
//!     .flat_map(|l| styled_rows(l, 40, &VENOM, VENOM.text, VENOM.panel))
//!     .collect();
//! assert_eq!(rows.first().map(|r| r.links.clone()), Some(vec!["https://example.com".to_string()]));
//! ```

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use unicode_width::UnicodeWidthStr;

use crate::domain::color::mix;
use crate::domain::palette::Palette;
use crate::domain::rich::{Kind, Marks, RichLine, wrap};

/// The style a set of marks gets in `palette`, over `fg` on `bg`.
pub fn mark_style(marks: Marks, palette: &Palette, fg: Color, bg: Color) -> Style {
    let mut style = Style::default().fg(fg).bg(bg);
    if marks.code {
        style = style.fg(palette.code_fg).bg(palette.code_bg);
    }
    if marks.link {
        style = style.fg(palette.link);
    }
    if marks.mention {
        style = style
            .fg(palette.mention)
            .bg(mix(bg, palette.mention, 0.18))
            .add_modifier(Modifier::BOLD);
    }
    let modifiers = [
        (marks.bold, Modifier::BOLD),
        (marks.italic, Modifier::ITALIC),
        (marks.underline, Modifier::UNDERLINED),
        (marks.strike, Modifier::CROSSED_OUT),
    ];
    for (on, modifier) in modifiers {
        if on {
            style = style.add_modifier(modifier);
        }
    }
    style
}

/// A wrapped, styled row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyledRow {
    /// The row's spans.
    pub spans: Vec<Span<'static>>,
    /// Its width in cells — at most the width it was wrapped to.
    pub width: usize,
    /// The links on it, in order.
    pub links: Vec<String>,
}

/// Wrap `line` to `width` cells and style each row: quotes get a bar and
/// italics, bullets a `•`, code a solid block the full width.
pub fn styled_rows(
    line: &RichLine,
    width: usize,
    palette: &Palette,
    fg: Color,
    bg: Color,
) -> Vec<StyledRow> {
    let width = width.max(1);
    let (first, rest, prefix_style) = match line.kind {
        // A bar or bullet needs room for itself and a character after it.
        _ if width < 3 => ("", "", Style::default().bg(bg)),
        Kind::Quote => ("▎ ", "▎ ", Style::default().fg(palette.faint).bg(bg)),
        Kind::Bullet => ("• ", "  ", Style::default().fg(palette.accent).bg(bg)),
        Kind::Text | Kind::Code => ("", "", Style::default().bg(bg)),
    };
    let line_fg = if line.kind == Kind::Quote {
        palette.muted
    } else {
        fg
    };
    let wrapped = wrap(line, width.saturating_sub(first.width()).max(1));
    wrapped
        .into_iter()
        .enumerate()
        .map(|(i, segs)| {
            let prefix = if i == 0 { first } else { rest };
            let mut spans = Vec::new();
            if !prefix.is_empty() {
                spans.push(Span::styled(prefix.to_string(), prefix_style));
            }
            let mut links: Vec<String> = Vec::new();
            let mut used = prefix.width();
            for seg in segs {
                let mut style = mark_style(seg.marks, palette, line_fg, bg);
                if line.kind == Kind::Quote {
                    style = style.add_modifier(Modifier::ITALIC);
                }
                if let Some(href) = &seg.href
                    && links.last() != Some(href)
                {
                    links.push(href.clone());
                }
                used += seg.width();
                spans.push(Span::styled(seg.text, style));
            }
            if line.kind == Kind::Code && used < width {
                spans.push(Span::styled(
                    " ".repeat(width - used),
                    Style::default().bg(palette.code_bg),
                ));
                used = width;
            }
            StyledRow {
                spans,
                width: used,
                links,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::palette::VENOM;
    use crate::domain::rich::parse;

    fn rows(html: &str, width: usize) -> Vec<StyledRow> {
        parse(html, true)
            .iter()
            .flat_map(|l| styled_rows(l, width, &VENOM, VENOM.text, VENOM.panel))
            .collect()
    }

    #[test]
    fn rows_never_exceed_their_width() {
        let long = "<p>word </p>".repeat(30);
        for width in [1, 3, 10, 40] {
            for row in rows(
                &format!("{long}<pre>a long code line here</pre><ul><li>x y z</li></ul>"),
                width,
            ) {
                assert!(row.width <= width, "{} > {width}", row.width);
            }
        }
    }

    #[test]
    fn code_is_a_solid_block() {
        let code = rows("<pre>ab</pre>", 10);
        assert_eq!(code.first().map(|r| r.width), Some(10));
    }

    #[test]
    fn quotes_and_bullets_get_their_marks() {
        let text: Vec<String> = rows("<blockquote>q</blockquote><ul><li>b</li></ul>", 20)
            .iter()
            .map(|r| r.spans.iter().map(|s| s.content.to_string()).collect())
            .collect();
        assert_eq!(text, ["▎ q", "• b"]);
    }

    #[test]
    fn marks_become_modifiers() {
        let marks = Marks {
            bold: true,
            strike: true,
            ..Marks::default()
        };
        let style = mark_style(marks, &VENOM, VENOM.text, VENOM.panel);
        assert!(
            style
                .add_modifier
                .contains(Modifier::BOLD | Modifier::CROSSED_OUT)
        );
    }
}
