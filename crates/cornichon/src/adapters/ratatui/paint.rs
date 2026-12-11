//! Painting primitives: gradient text, the flowing focus border, avatars,
//! keycaps, the mode pill, skeleton bars, and the whole-buffer passes that
//! dim a backdrop or fit colours to the terminal.
//!
//! Everything animated takes a time `t` in seconds, so the same moment
//! always paints the same way.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;

use crate::domain::color::{ColorDepth, fit, ink_for, mix};
use crate::domain::motion::{glow, sweep};
use crate::domain::palette::Palette;
use crate::domain::spinner::{SpinnerStyle, Tick};
use crate::domain::text::initials;

/// `count` positions spread over `0.0..1.0`.
fn fraction(i: usize, count: usize) -> f32 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "screen positions are far below f32's exact integer range"
    )]
    let value = i as f32 / count.max(1) as f32;
    value
}

/// Text painted along the palette's gradient, one colour per character.
///
/// `phase` slides the gradient along the text; `shimmer`, when given a
/// time, sweeps a bright band across it.
///
/// ```
/// use cornichon::adapters::ratatui::paint::gradient_text;
/// use cornichon::domain::palette::VENOM;
/// use ratatui::style::Modifier;
///
/// let spans = gradient_text("hello", &VENOM, 0.0, None, Modifier::BOLD);
/// assert_eq!(spans.len(), 5);
/// ```
pub fn gradient_text(
    text: &str,
    palette: &Palette,
    phase: f32,
    shimmer: Option<f32>,
    modifier: Modifier,
) -> Vec<Span<'static>> {
    let count = text.chars().count();
    text.chars()
        .enumerate()
        .map(|(i, ch)| {
            let x = fraction(i, count);
            let mut color = palette.cycle_at(x.mul_add(0.5, phase));
            if let Some(t) = shimmer {
                color = mix(
                    color,
                    palette.highlight(),
                    glow(x, sweep(t, 0.45), 0.12) * 0.75,
                );
            }
            Span::styled(
                ch.to_string(),
                Style::default().fg(color).add_modifier(modifier),
            )
        })
        .collect()
}

/// Whether a cell holds a border glyph rather than title text.
fn is_border_glyph(symbol: &str) -> bool {
    matches!(
        symbol,
        "─" | "│"
            | "╭"
            | "╮"
            | "╰"
            | "╯"
            | "┌"
            | "┐"
            | "└"
            | "┘"
            | "━"
            | "┃"
            | "╴"
            | "╶"
    )
}

/// The cells of `area`'s edge, clockwise from the top-left corner.
fn perimeter(area: Rect) -> Vec<(u16, u16)> {
    let mut cells = Vec::new();
    if area.width < 2 || area.height < 2 {
        return cells;
    }
    let (left, top) = (area.left(), area.top());
    let (right, bottom) = (area.right() - 1, area.bottom() - 1);
    cells.extend((left..=right).map(|x| (x, top)));
    cells.extend((top + 1..=bottom).map(|y| (right, y)));
    cells.extend((left..right).rev().map(|x| (x, bottom)));
    cells.extend((top + 1..bottom).rev().map(|y| (left, y)));
    cells
}

/// Recolour a pane's border so the palette's gradient flows round it.
///
/// Only box-drawing cells change, so a title over the border keeps its
/// colours. `strength` fades the effect from the palette's line colour
/// (`0.0`) to the full gradient (`1.0`).
pub fn flow_border(buf: &mut Buffer, area: Rect, palette: &Palette, t: f32, strength: f32) {
    let cells = perimeter(area);
    let count = cells.len();
    for (i, (x, y)) in cells.into_iter().enumerate() {
        if let Some(cell) = buf.cell_mut((x, y))
            && is_border_glyph(cell.symbol())
        {
            let flow = palette.cycle_at(t.mul_add(-0.12, fraction(i, count)));
            cell.fg = mix(palette.line, flow, strength);
        }
    }
}

/// Darken everything in `area` toward `toward` — the backdrop behind a
/// modal.
pub fn dim_area(buf: &mut Buffer, area: Rect, toward: Color, amount: f32) {
    let area = area.intersection(buf.area);
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(cell) = buf.cell_mut((x, y)) {
                if cell.fg != Color::Reset {
                    cell.fg = mix(cell.fg, toward, amount);
                }
                if cell.bg != Color::Reset {
                    cell.bg = mix(cell.bg, toward, amount);
                }
            }
        }
    }
}

/// Fit every colour in `area` to the terminal: on a 256-colour terminal,
/// 24-bit colours become their nearest palette entry. Run it last.
pub fn quantize(buf: &mut Buffer, area: Rect, depth: ColorDepth) {
    if depth == ColorDepth::TrueColor {
        return;
    }
    let area = area.intersection(buf.area);
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(cell) = buf.cell_mut((x, y)) {
                cell.fg = fit(cell.fg, depth);
                cell.bg = fit(cell.bg, depth);
            }
        }
    }
}

/// A round avatar: `▐AB▌`, four cells, in `color`, on `surface`.
pub fn avatar(name: &str, color: Color, surface: Color) -> Vec<Span<'static>> {
    let edge = Style::default().fg(color).bg(surface);
    vec![
        Span::styled("▐", edge),
        Span::styled(
            initials(name),
            Style::default()
                .fg(ink_for(color))
                .bg(color)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("▌", edge),
    ]
}

/// A key and what it does: ` key ` on a raised chip, then the description.
pub fn keycap(key: &str, what: &str, palette: &Palette) -> Vec<Span<'static>> {
    vec![
        Span::styled(
            format!(" {key} "),
            Style::default()
                .fg(palette.text)
                .bg(palette.raised)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!(" {what}  "), Style::default().fg(palette.faint)),
    ]
}

/// A mode pill — ` LABEL ` — trailing off into the background through
/// shaded blocks.
pub fn mode_pill(label: &str, color: Color, background: Color) -> Vec<Span<'static>> {
    vec![
        Span::styled(
            format!(" {label} "),
            Style::default()
                .fg(ink_for(color))
                .bg(color)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "▓",
            Style::default()
                .fg(mix(color, background, 0.25))
                .bg(background),
        ),
        Span::styled(
            "▒",
            Style::default()
                .fg(mix(color, background, 0.5))
                .bg(background),
        ),
        Span::styled(
            "░ ",
            Style::default()
                .fg(mix(color, background, 0.75))
                .bg(background),
        ),
    ]
}

/// A spinner frame for time `t`, at about twelve frames a second.
pub fn spinner(t: f32) -> &'static str {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "frame counter; clamped non-negative and wraps harmlessly"
    )]
    let frame = (t.max(0.0) * 12.0) as u32;
    SpinnerStyle::Dots.frame_at(Tick(frame))
}

/// A skeleton placeholder bar: `width` cells starting at column `x0` of a
/// row `row_width` wide, with a shimmer sweeping across.
pub fn skeleton_bar(
    x0: usize,
    width: usize,
    row_width: usize,
    palette: &Palette,
    t: f32,
) -> Vec<Span<'static>> {
    let bright = mix(palette.raised, palette.muted, 0.35);
    let band = sweep(t, 0.7);
    let mut spans = vec![Span::raw(" ".repeat(x0))];
    spans.extend((0..width).map(|i| {
        let x = fraction(x0 + i, row_width);
        let color = mix(palette.raised, bright, glow(x, band, 0.08));
        Span::styled(" ", Style::default().bg(color))
    }));
    spans
}

#[cfg(test)]
mod tests {
    use ratatui::widgets::{Block, BorderType, Borders, Widget};

    use super::*;
    use crate::domain::palette::{SYNTHWAVE, VENOM};

    #[test]
    fn the_flowing_border_leaves_titles_alone() {
        let area = Rect::new(0, 0, 12, 4);
        let mut buf = Buffer::empty(area);
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title("Hi")
            .render(area, &mut buf);
        flow_border(&mut buf, area, &VENOM, 0.0, 1.0);
        assert_eq!(buf.cell((1, 0)).map(|c| c.fg), Some(Color::Reset));
        assert_ne!(buf.cell((0, 0)).map(|c| c.fg), Some(Color::Reset));
    }

    #[test]
    fn the_perimeter_visits_every_edge_cell_once() {
        let cells = perimeter(Rect::new(2, 3, 5, 4));
        assert_eq!(cells.len(), 2 * 5 + 2 * 4 - 4);
        assert_eq!(perimeter(Rect::new(0, 0, 1, 9)).len(), 0);
    }

    #[test]
    fn quantizing_maps_rgb_and_keeps_named() {
        let area = Rect::new(0, 0, 2, 1);
        let mut buf = Buffer::empty(area);
        if let Some(cell) = buf.cell_mut((0, 0)) {
            cell.fg = Color::Rgb(255, 0, 0);
            cell.bg = Color::Blue;
        }
        quantize(&mut buf, area, ColorDepth::Ansi256);
        assert_eq!(buf.cell((0, 0)).map(|c| c.fg), Some(Color::Indexed(196)));
        assert_eq!(buf.cell((0, 0)).map(|c| c.bg), Some(Color::Blue));
    }

    #[test]
    fn dimming_skips_the_terminal_default() {
        let area = Rect::new(0, 0, 1, 1);
        let mut buf = Buffer::empty(area);
        dim_area(&mut buf, Rect::new(0, 0, 9, 9), Color::Rgb(0, 0, 0), 0.5);
        assert_eq!(buf.cell((0, 0)).map(|c| c.fg), Some(Color::Reset));
    }

    #[test]
    fn avatars_are_four_cells() {
        let width: usize = avatar("Ada Lovelace", SYNTHWAVE.accent, SYNTHWAVE.panel)
            .iter()
            .map(Span::width)
            .sum();
        assert_eq!(width, 4);
    }

    #[test]
    fn skeletons_and_spinners_cover_their_range() {
        let spans = skeleton_bar(2, 5, 20, &VENOM, 1.5);
        assert_eq!(spans.iter().map(Span::width).sum::<usize>(), 7);
        assert_eq!(spinner(-3.0).chars().count(), 1);
        assert_eq!(spinner(9_999.0).chars().count(), 1);
    }
}
