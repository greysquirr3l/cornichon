//! [`ToastView`]: draws a [`ToastStack`] in the top-right of an area,
//! newest on top, sliding in and fading out.
//!
//! ```
//! use std::time::Instant;
//! use cornichon::adapters::ratatui::toast::ToastView;
//! use cornichon::application::toast::{ToastKind, ToastStack};
//! use cornichon::domain::{motion::Motion, palette::EMBER};
//! use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
//!
//! let now = Instant::now();
//! let mut stack = ToastStack::default();
//! stack.push(ToastKind::Message, "Ada", "lunch?", now);
//! let area = Rect::new(0, 0, 80, 20);
//! let mut buf = Buffer::empty(area);
//! ToastView::new(&stack, &EMBER, now).motion(Motion::Off).render(area, &mut buf);
//! ```

use std::time::Instant;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Widget};

use crate::application::toast::{ToastKind, ToastStack};
use crate::domain::color::mix;
use crate::domain::motion::{Motion, ease_out_cubic};
use crate::domain::palette::Palette;
use crate::domain::text::{truncate, wrap};

/// How long a toast takes to slide in, in seconds.
const SLIDE: f32 = 0.3;

/// The share of a toast's life spent fading out at the end.
const FADE: f32 = 0.15;

/// Draws a [`ToastStack`].
#[derive(Debug, Clone, Copy)]
pub struct ToastView<'a> {
    stack: &'a ToastStack,
    palette: &'a Palette,
    now: Instant,
    motion: Motion,
    width: u16,
}

impl<'a> ToastView<'a> {
    /// A view of `stack` as it stands at `now`.
    pub const fn new(stack: &'a ToastStack, palette: &'a Palette, now: Instant) -> Self {
        Self {
            stack,
            palette,
            now,
            motion: Motion::Full,
            width: 46,
        }
    }

    /// How much moves.
    #[must_use]
    pub const fn motion(mut self, motion: Motion) -> Self {
        self.motion = motion;
        self
    }

    /// How wide each toast is, at most.
    #[must_use]
    pub const fn width(mut self, width: u16) -> Self {
        self.width = width;
        self
    }

    const fn color(&self, kind: ToastKind) -> Color {
        match kind {
            ToastKind::Info => self.palette.accent,
            ToastKind::Success => self.palette.ok,
            ToastKind::Error => self.palette.danger,
            ToastKind::Message => self.palette.accent2,
        }
    }
}

impl Widget for ToastView<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let palette = self.palette;
        let width = self.width.min(area.width.saturating_sub(4));
        if width < 16 {
            return;
        }
        let mut y = area.y + 1;
        for toast in self.stack.toasts().iter().rev() {
            let (slide, fade) = if self.motion.transitions() {
                let age = toast.age(self.now);
                (
                    1.0 - ease_out_cubic(toast.lived(self.now).as_secs_f32() / SLIDE),
                    ((age - (1.0 - FADE)) / FADE).clamp(0.0, 1.0),
                )
            } else {
                (0.0, 0.0)
            };
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "slide is in 0..=1, so the product fits the toast's width"
            )]
            let offset = (slide * f32::from(width + 2)) as u16;
            let x = area
                .right()
                .saturating_sub(width + 2)
                .saturating_add(offset);
            let shown = area.right().saturating_sub(x).min(width);
            // The body is wrapped, not cut: a message that is too long
            // for the toast gets another line rather than an ellipsis.
            let body = wrap(&toast.body, usize::from(width.saturating_sub(4)));
            let height = 3u16.saturating_add(u16::try_from(body.len()).unwrap_or(u16::MAX));
            if shown < 4 || y + height > area.bottom() {
                continue;
            }
            let rect = Rect::new(x, y, shown, height);
            let color = self.color(toast.kind);
            let fg = |c: Color| mix(c, palette.raised, fade);
            let block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(fg(color)))
                .style(Style::default().bg(palette.raised));
            let inner = block.inner(rect);
            Clear.render(rect, buf);
            block.render(rect, buf);
            let mut lines = vec![Line::from(vec![
                Span::styled(
                    format!("{} ", toast.kind.icon()),
                    Style::default().fg(fg(color)),
                ),
                Span::styled(
                    truncate(&toast.title, usize::from(width.saturating_sub(6))),
                    Style::default()
                        .fg(fg(palette.text))
                        .add_modifier(Modifier::BOLD),
                ),
            ])];
            for line in &body {
                lines.push(Line::from(Span::styled(
                    format!("  {line}"),
                    Style::default().fg(fg(palette.muted)),
                )));
            }
            Paragraph::new(lines).render(inner, buf);
            y += height;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::domain::palette::VENOM;

    fn screen(buf: &Buffer) -> String {
        let area = buf.area;
        (area.top()..area.bottom())
            .map(|y| {
                (area.left()..area.right())
                    .filter_map(|x| buf.cell((x, y)).map(|c| c.symbol().to_string()))
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn toasts_settle_at_the_right_edge() {
        let now = Instant::now();
        let mut stack = ToastStack::default();
        stack.push(ToastKind::Error, "Not sent", "offline", now);
        let area = Rect::new(0, 0, 80, 12);
        let mut buf = Buffer::empty(area);
        ToastView::new(&stack, &VENOM, now + Duration::from_secs(1)).render(area, &mut buf);
        let text = screen(&buf);
        assert!(text.contains("✖ Not sent"), "{text}");
        assert!(text.contains("offline"));
    }

    #[test]
    fn a_long_body_is_wrapped_and_not_cut() {
        let now = Instant::now();
        let mut stack = ToastStack::default();
        let body = "the app registration has not been given Chat.Read.All — the service says: \
                    Missing role permissions on the request. API requires one of \
                    'Chat.Read.All, Chat.ReadWrite.All'. Roles on the request ''.";
        stack.push(ToastKind::Error, "Something went wrong", body, now);
        let area = Rect::new(0, 0, 80, 20);
        let mut buf = Buffer::empty(area);
        ToastView::new(&stack, &VENOM, now + Duration::from_secs(1)).render(area, &mut buf);
        let text = screen(&buf);
        assert!(text.contains("Chat.ReadWrite.All"), "{text}");
        assert!(text.contains("Roles on the request"), "{text}");
    }

    #[test]
    fn a_toast_still_sliding_in_is_partly_off_screen() {
        let now = Instant::now();
        let mut stack = ToastStack::default();
        stack.push(ToastKind::Info, "A long title for a toast", "", now);
        let area = Rect::new(0, 0, 80, 12);
        let mut buf = Buffer::empty(area);
        ToastView::new(&stack, &VENOM, now).render(area, &mut buf);
        assert!(!screen(&buf).contains("A long title"));
    }

    #[test]
    fn tiny_areas_are_left_alone() {
        let now = Instant::now();
        let mut stack = ToastStack::default();
        stack.push(ToastKind::Info, "x", "y", now);
        for (w, h) in [(0, 0), (10, 3), (20, 2)] {
            let area = Rect::new(0, 0, w, h);
            let mut buf = Buffer::empty(area);
            ToastView::new(&stack, &VENOM, now).render(area, &mut buf);
        }
    }
}
