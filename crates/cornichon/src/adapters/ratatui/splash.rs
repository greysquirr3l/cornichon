//! [`Splash`]: an opening screen.
//!
//! A wordmark decrypts out of falling glyph rain, a shimmer sweeps across
//! it, a tagline types itself out, a snake slithers underneath, and a
//! status line says what is happening. Every part answers to [`Motion`]:
//! reduced motion keeps the reveal but drops the rain, shimmer and snake;
//! no motion shows the finished frame.
//!
//! ```
//! use cornichon::adapters::ratatui::splash::Splash;
//! use cornichon::domain::{motion::Motion, palette::SYNTHWAVE};
//! use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
//!
//! let area = Rect::new(0, 0, 100, 30);
//! let mut buf = Buffer::empty(area);
//! Splash::new("cornichon", &SYNTHWAVE)
//!     .tagline("a beautiful terminal toolkit")
//!     .status("loading")
//!     .time(2.5)
//!     .motion(Motion::Full)
//!     .render(area, &mut buf);
//! ```

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::Widget;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::adapters::ratatui::paint::{gradient_text, spinner};
use crate::domain::color::mix;
use crate::domain::motion::{Motion, glow, sweep};
use crate::domain::palette::Palette;
use crate::domain::wordmark::{HEIGHT, Wordmark};

/// Seconds the wordmark takes to decrypt.
const REVEAL: f32 = 1.1;

/// An opening screen. Build it each frame with the current time.
#[derive(Debug, Clone)]
pub struct Splash<'a> {
    title: &'a str,
    wordmark: Wordmark,
    palette: &'a Palette,
    tagline: &'a str,
    status: &'a str,
    footer: &'a str,
    t: f32,
    motion: Motion,
    snake: bool,
}

impl<'a> Splash<'a> {
    /// A splash for `title`, set in the block font.
    pub fn new(title: &'a str, palette: &'a Palette) -> Self {
        Self {
            title,
            wordmark: Wordmark::new(title),
            palette,
            tagline: "",
            status: "",
            footer: "any key to skip",
            t: 0.0,
            motion: Motion::Full,
            snake: true,
        }
    }

    /// The line under the wordmark.
    #[must_use]
    pub const fn tagline(mut self, tagline: &'a str) -> Self {
        self.tagline = tagline;
        self
    }

    /// What is happening, beside a spinner at the bottom.
    #[must_use]
    pub const fn status(mut self, status: &'a str) -> Self {
        self.status = status;
        self
    }

    /// The faint last line.
    #[must_use]
    pub const fn footer(mut self, footer: &'a str) -> Self {
        self.footer = footer;
        self
    }

    /// Seconds since the splash opened.
    #[must_use]
    pub const fn time(mut self, t: f32) -> Self {
        self.t = t;
        self
    }

    /// How much moves.
    #[must_use]
    pub const fn motion(mut self, motion: Motion) -> Self {
        self.motion = motion;
        self
    }

    /// Whether the snake crosses.
    #[must_use]
    pub const fn snake(mut self, snake: bool) -> Self {
        self.snake = snake;
        self
    }
}

/// A cheap, stable hash for per-cell randomness.
const fn hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 13;
    h
}

fn rain_glyph(palette: &Palette, seed: u32) -> char {
    let count = palette.rain.chars().count().max(1);
    let index = usize::try_from(seed).unwrap_or(0) % count;
    palette.rain.chars().nth(index).unwrap_or('·')
}

fn put(buf: &mut Buffer, x: u16, y: u16, symbol: &str, style: Style) {
    if let Some(cell) = buf.cell_mut((x, y)) {
        cell.set_symbol(symbol);
        cell.set_style(style);
    }
}

/// Write `text` at `(x, y)`, one cell per character's width.
fn put_str(buf: &mut Buffer, x: u16, y: u16, text: &str, style: Style) {
    let mut x = x;
    for ch in text.chars() {
        put(buf, x, y, &ch.to_string(), style);
        x = x.saturating_add(u16::try_from(ch.width().unwrap_or(1)).unwrap_or(1));
    }
}

/// `text` centred in `area` on row `y`.
fn centered(buf: &mut Buffer, area: Rect, y: u16, text: &str, style: Style) {
    let width = u16::try_from(text.width()).unwrap_or(u16::MAX);
    put_str(
        buf,
        area.x + area.width.saturating_sub(width) / 2,
        y,
        text,
        style,
    );
}

/// A position as a fraction, for gradients.
fn fraction(i: u16, of: u16) -> f32 {
    f32::from(i) / f32::from(of.max(1))
}

impl Splash<'_> {
    /// Columns of glyphs falling at their own speeds.
    fn rain(&self, buf: &mut Buffer, area: Rect) {
        let palette = self.palette;
        let t = self.t;
        let height = f32::from(area.height);
        for col in (0..area.width).step_by(2) {
            let seed = hash(u32::from(col), 1);
            let fall_rate = f32::from(u16::try_from(seed % 11).unwrap_or(0)) + 5.0;
            let length = u16::try_from(seed % 15).unwrap_or(0) + 5;
            let offset = f32::from(u16::try_from(seed % 97).unwrap_or(0));
            let head = t
                .mul_add(fall_rate, offset)
                .rem_euclid(f32::from(length).mul_add(2.0, height))
                - f32::from(length);
            let tint = palette.gradient_at(fraction(col, area.width));
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "frame counter; non-negative and wraps harmlessly"
            )]
            let tick = (t.max(0.0) * 9.0) as u32;
            for k in 0..=length {
                let row = head - f32::from(k);
                if row < 0.0 || row >= height {
                    continue;
                }
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "checked to lie within the area's height just above"
                )]
                let y = area.top() + row as u16;
                let glyph = rain_glyph(
                    palette,
                    hash(
                        u32::from(col) * 131 + u32::from(k),
                        tick / (1 + u32::from(k) % 3),
                    ),
                );
                let color = if k == 0 {
                    mix(tint, Color::Rgb(255, 255, 255), 0.6)
                } else {
                    mix(palette.bg, tint, (1.0 - fraction(k, length)) * 0.45)
                };
                put(
                    buf,
                    area.left() + col,
                    y,
                    &glyph.to_string(),
                    Style::default().fg(color).bg(palette.bg),
                );
            }
        }
    }

    /// The wordmark, decrypting column by column, then shimmering.
    fn wordmark(&self, buf: &mut Buffer, area: Rect, top: u16) {
        let palette = self.palette;
        let t = self.t;
        let bg = Style::default().bg(palette.bg);
        let width = u16::try_from(self.wordmark.width()).unwrap_or(u16::MAX);
        let left = area.left() + area.width.saturating_sub(width) / 2;
        let reveal = if self.motion.transitions() {
            REVEAL
        } else {
            0.0
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "frame counter; non-negative and wraps harmlessly"
        )]
        let tick = (t.max(0.0) * 20.0) as u32;
        for (row_index, row) in (0_u16..).zip(self.wordmark.rows()) {
            for (col, ch) in (0_u16..).zip(row.chars()) {
                if ch == ' ' {
                    continue;
                }
                let x = left + col;
                let y = top + row_index;
                let fx = fraction(col, width);
                let jitter =
                    f32::from(u16::try_from(hash(u32::from(col), 7) % 100).unwrap_or(0)) / 100.0;
                let delay = fx.mul_add(0.7, jitter * 0.3) * reveal;
                if t < delay {
                    let glyph = rain_glyph(
                        palette,
                        hash(u32::from(col) * 7 + u32::from(row_index), tick),
                    );
                    put(
                        buf,
                        x,
                        y,
                        &glyph.to_string(),
                        bg.fg(mix(palette.bg, palette.accent, 0.55)),
                    );
                    continue;
                }
                let mut color = palette.gradient_at(fx);
                if self.motion.ambient() {
                    color = mix(
                        color,
                        palette.highlight(),
                        glow(fx, sweep(t, 0.45), 0.07) * 0.8,
                    );
                }
                if !Wordmark::is_face(ch) {
                    color = mix(color, palette.bg, 0.55);
                }
                let landed = t - delay;
                if self.motion.transitions() && landed < 0.25 {
                    color = mix(color, Color::Rgb(255, 255, 255), 1.0 - landed / 0.25);
                }
                put(
                    buf,
                    x,
                    y,
                    &ch.to_string(),
                    bg.fg(color).add_modifier(Modifier::BOLD),
                );
            }
        }
    }

    /// A snake slithering left to right along a sine wave.
    fn draw_snake(&self, buf: &mut Buffer, area: Rect, y0: u16) {
        const LENGTH: i32 = 22;
        let palette = self.palette;
        let t = if self.motion.ambient() { self.t } else { 2.2 };
        let width = i32::from(area.width);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a small screen position; wraps through rem_euclid"
        )]
        let head = ((t * 16.0) as i32).rem_euclid(width + LENGTH * 2) - LENGTH;
        let bg = Style::default().bg(palette.bg);
        for i in 0..LENGTH {
            let x = head - i;
            let Ok(cx) = u16::try_from(x) else {
                continue;
            };
            if x >= width {
                continue;
            }
            let wave = f32::from(cx).mul_add(0.32, -t * 6.0).sin();
            let y = if wave > 0.35 {
                y0
            } else if wave < -0.35 {
                y0 + 2
            } else {
                y0 + 1
            };
            let along = f32::from(u16::try_from(i).unwrap_or(0))
                / f32::from(u16::try_from(LENGTH).unwrap_or(1));
            let body = palette.gradient_at(1.0 - along);
            let (glyph, color) = match i {
                0 => ("◆", palette.accent2),
                _ if i == LENGTH - 1 => ("·", body),
                _ if i > LENGTH - 5 => ("•", body),
                _ if i % 2 == 0 => ("●", body),
                _ => ("◉", mix(body, palette.bg, 0.2)),
            };
            put(buf, area.left() + cx, y, glyph, bg.fg(color));
            if i == 0 && (t * 3.0).fract() < 0.45 && x + 1 < width {
                put(buf, area.left() + cx + 1, y, "‹", bg.fg(palette.danger));
            }
        }
    }
}

impl Widget for &Splash<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        let palette = self.palette;
        let t = self.t;
        let bg = Style::default().bg(palette.bg);
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                put(buf, x, y, " ", bg);
            }
        }
        if self.motion.ambient() {
            self.rain(buf, area);
        }

        let mark_width = u16::try_from(self.wordmark.width()).unwrap_or(u16::MAX);
        let big = mark_width > 0 && area.width >= mark_width + 4 && area.height >= 18;
        let mark_height: u16 = if big {
            u16::try_from(HEIGHT).unwrap_or(6)
        } else {
            1
        };
        let block_height = mark_height + 6;
        let top = area.top() + area.height.saturating_sub(block_height) / 2;

        // A calm panel behind the wordmark, so the rain frames it.
        let panel_width = (if big { mark_width + 8 } else { 40 }).min(area.width);
        let panel_left = area.left() + (area.width - panel_width) / 2;
        for y in top.saturating_sub(2)..(top + block_height + 1).min(area.bottom()) {
            for x in panel_left..panel_left + panel_width {
                put(buf, x, y, " ", bg);
            }
        }

        if big {
            self.wordmark(buf, area, top);
        } else {
            let small = format!("▓▒░ {} ░▒▓", self.title.to_uppercase());
            let spans = gradient_text(
                &small,
                palette,
                0.0,
                self.motion.ambient().then_some(t),
                Modifier::BOLD,
            );
            let width = u16::try_from(small.width()).unwrap_or(0);
            let left = area.left() + area.width.saturating_sub(width) / 2;
            for (x, span) in (left..).zip(spans) {
                put(buf, x, top, &span.content, span.style.bg(palette.bg));
            }
        }

        // The tagline types itself out once the wordmark lands.
        let tagline_y = top + mark_height + 1;
        let typed = if self.motion.transitions() {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a character count; non-negative"
            )]
            let n = ((t - REVEAL).max(0.0) * 45.0) as usize;
            n
        } else {
            usize::MAX
        };
        let shown: String = self.tagline.chars().take(typed).collect();
        let tag_width = u16::try_from(self.tagline.width()).unwrap_or(0);
        let tag_left = area.left() + area.width.saturating_sub(tag_width) / 2;
        put_str(
            buf,
            tag_left,
            tagline_y,
            &shown,
            bg.fg(palette.muted).add_modifier(Modifier::ITALIC),
        );
        if typed < self.tagline.chars().count() && (t * 2.0).fract() < 0.5 {
            let x = tag_left + u16::try_from(shown.width()).unwrap_or(0);
            put(buf, x, tagline_y, "▌", bg.fg(palette.accent));
        }

        if self.snake && tagline_y + 3 < area.bottom() {
            self.draw_snake(buf, area, tagline_y + 2);
        }

        let status_y = area.bottom().saturating_sub(2);
        if !self.status.is_empty() && status_y > tagline_y {
            let spin = if self.motion.ambient() {
                spinner(t)
            } else {
                "◆"
            };
            centered(
                buf,
                area,
                status_y,
                &format!("{spin}  {}", self.status),
                bg.fg(palette.muted),
            );
        }
        if !self.footer.is_empty() && status_y + 1 > tagline_y {
            centered(buf, area, status_y + 1, self.footer, bg.fg(palette.faint));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::palette::{PALETTES, VENOM};

    fn text(buf: &Buffer) -> String {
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
    fn the_splash_draws_at_any_size_and_moment() {
        for palette in PALETTES {
            for (w, h) in [(120, 40), (60, 20), (10, 4), (1, 1), (0, 0)] {
                let area = Rect::new(0, 0, w, h);
                let mut buf = Buffer::empty(area);
                for t in [0.0, 0.3, 1.0, 5.0, 999.0, -1.0] {
                    for motion in [Motion::Full, Motion::Reduced, Motion::Off] {
                        Splash::new("boomslang", &palette)
                            .tagline("tag")
                            .status("status")
                            .time(t)
                            .motion(motion)
                            .render(area, &mut buf);
                    }
                }
            }
        }
    }

    #[test]
    fn the_finished_frame_shows_everything() {
        let area = Rect::new(0, 0, 100, 30);
        let mut buf = Buffer::empty(area);
        Splash::new("hi", &VENOM)
            .tagline("a tagline")
            .status("ready")
            .time(9.0)
            .motion(Motion::Off)
            .render(area, &mut buf);
        let screen = text(&buf);
        assert!(screen.contains("██╗  ██╗"));
        assert!(screen.contains("a tagline"));
        assert!(screen.contains("ready"));
        assert!(screen.contains("any key to skip"));
    }

    #[test]
    fn a_narrow_screen_gets_the_small_wordmark() {
        let area = Rect::new(0, 0, 50, 20);
        let mut buf = Buffer::empty(area);
        Splash::new("boomslang", &VENOM)
            .motion(Motion::Off)
            .render(area, &mut buf);
        assert!(text(&buf).contains("BOOMSLANG"));
    }
}
