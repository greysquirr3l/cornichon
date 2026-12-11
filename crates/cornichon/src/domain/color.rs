//! Colour arithmetic: blending, gradients, brightness, and the mapping from
//! 24-bit colour onto the xterm 256-colour palette.
//!
//! Everything here is a pure function of its inputs. Terminal detection is
//! [`ColorDepth::resolve`], which takes the environment as an argument so it
//! can be tested; [`TermEnv::current`](crate::ports::TermEnv::current) reads
//! the real one.

use ratatui::style::Color;

/// The RGB components of a colour. Named colours get the common xterm
/// defaults; `Reset` and indexed colours come back as mid-grey, since their
/// real value belongs to the terminal.
///
/// ```
/// use cornichon::domain::color::rgb;
/// use ratatui::style::Color;
///
/// assert_eq!(rgb(Color::Rgb(1, 2, 3)), (1, 2, 3));
/// ```
pub const fn rgb(color: Color) -> (u8, u8, u8) {
    match color {
        Color::Rgb(r, g, b) => (r, g, b),
        Color::Black => (0, 0, 0),
        Color::Red => (205, 49, 49),
        Color::Green => (13, 188, 121),
        Color::Yellow => (229, 229, 16),
        Color::Blue => (36, 114, 200),
        Color::Magenta => (188, 63, 188),
        Color::Cyan => (17, 168, 205),
        Color::Gray => (204, 204, 204),
        Color::DarkGray => (102, 102, 102),
        Color::LightRed => (241, 76, 76),
        Color::LightGreen => (35, 209, 139),
        Color::LightYellow => (245, 245, 67),
        Color::LightBlue => (59, 142, 234),
        Color::LightMagenta => (214, 112, 214),
        Color::LightCyan => (41, 184, 219),
        Color::White => (229, 229, 229),
        Color::Indexed(_) | Color::Reset => (128, 128, 128),
    }
}

/// A colour from a `0xRRGGBB` literal, usable in `const` palettes.
///
/// ```
/// use cornichon::domain::color::hex;
/// use ratatui::style::Color;
///
/// assert_eq!(hex(0x10_20_30), Color::Rgb(0x10, 0x20, 0x30));
/// ```
pub const fn hex(value: u32) -> Color {
    let [_, r, g, b] = value.to_be_bytes();
    Color::Rgb(r, g, b)
}

/// One channel of a blend, rounded and clamped to a byte.
fn channel(from: u8, to: u8, t: f32) -> u8 {
    let value = (f32::from(to) - f32::from(from)).mul_add(t, f32::from(from));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to the byte range on the line above"
    )]
    let byte = value.round().clamp(0.0, 255.0) as u8;
    byte
}

/// `a` blended toward `b` by `t` in `0.0..=1.0`.
///
/// `Reset` cannot be blended — its value belongs to the terminal — so a
/// blend from it snaps to whichever end `t` is nearer.
///
/// ```
/// use cornichon::domain::color::mix;
/// use ratatui::style::Color;
///
/// let grey = mix(Color::Rgb(0, 0, 0), Color::Rgb(255, 255, 255), 0.5);
/// assert_eq!(grey, Color::Rgb(128, 128, 128));
/// ```
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    if a == Color::Reset || b == Color::Reset {
        return if t >= 0.5 { b } else { a };
    }
    let t = t.clamp(0.0, 1.0);
    let (ar, ag, ab) = rgb(a);
    let (br, bg, bb) = rgb(b);
    Color::Rgb(channel(ar, br, t), channel(ag, bg, t), channel(ab, bb, t))
}

/// The colour at `t` in `0.0..=1.0` along evenly spaced `stops`.
///
/// ```
/// use cornichon::domain::color::gradient;
/// use ratatui::style::Color;
///
/// let stops = [Color::Rgb(0, 0, 0), Color::Rgb(200, 0, 0), Color::Rgb(200, 200, 0)];
/// assert_eq!(gradient(&stops, 0.5), Color::Rgb(200, 0, 0));
/// ```
pub fn gradient(stops: &[Color], t: f32) -> Color {
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return Color::Reset;
    };
    if stops.len() == 1 {
        return *first;
    }
    let t = t.clamp(0.0, 1.0);
    if t >= 1.0 {
        return *last;
    }
    let segments = stops.len() - 1;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a gradient has a handful of stops, far below f32's exact range"
    )]
    let position = t * segments as f32;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "position is non-negative and below the stop count"
    )]
    let index = (position.floor() as usize).min(segments - 1);
    #[expect(
        clippy::cast_precision_loss,
        reason = "index is below the stop count"
    )]
    let local = position - index as f32;
    match (stops.get(index), stops.get(index + 1)) {
        (Some(a), Some(b)) => mix(*a, *b, local),
        _ => *last,
    }
}

/// Perceived brightness in `0.0..=1.0` (Rec. 709 weights).
pub fn luminance(color: Color) -> f32 {
    let (r, g, b) = rgb(color);
    0.0722f32.mul_add(
        f32::from(b),
        0.2126f32.mul_add(f32::from(r), 0.7152 * f32::from(g)),
    ) / 255.0
}

/// Black or white, whichever reads better on `background`.
pub fn ink_for(background: Color) -> Color {
    if luminance(background) > 0.55 {
        Color::Rgb(16, 16, 16)
    } else {
        Color::Rgb(250, 250, 250)
    }
}

/// The xterm 6×6×6 cube's channel levels.
const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];

/// The nearest cube level to `v`, as `(index, level)`.
fn nearest_level(v: u8) -> (u8, u8) {
    let mut best = (0_u8, 0_u8, u8::MAX);
    for (index, level) in (0_u8..).zip(LEVELS) {
        let distance = v.abs_diff(level);
        if distance < best.2 {
            best = (index, level, distance);
        }
    }
    (best.0, best.1)
}

/// Squared distance between two colours.
fn distance(a: (u8, u8, u8), b: (u8, u8, u8)) -> u32 {
    let d = |x: u8, y: u8| u32::from(x.abs_diff(y)).pow(2);
    d(a.0, b.0) + d(a.1, b.1) + d(a.2, b.2)
}

/// The nearest xterm-256 index for an RGB colour: the closer of the colour
/// cube and the 24-step grey ramp.
///
/// ```
/// use cornichon::domain::color::to_ansi256;
///
/// assert_eq!(to_ansi256(255, 0, 0), 196);
/// assert_eq!(to_ansi256(128, 128, 128), 244);
/// ```
pub fn to_ansi256(r: u8, g: u8, b: u8) -> u8 {
    let (ri, rv) = nearest_level(r);
    let (gi, gv) = nearest_level(g);
    let (bi, bv) = nearest_level(b);
    let cube = 16 + 36 * ri + 6 * gi + bi;
    let cube_error = distance((r, g, b), (rv, gv, bv));

    let average = (u16::from(r) + u16::from(g) + u16::from(b)) / 3;
    let step = u8::try_from((average.saturating_sub(3) / 10).min(23)).unwrap_or(23);
    let grey = 8 + 10 * step;
    let grey_error = distance((r, g, b), (grey, grey, grey));

    if grey_error < cube_error { 232 + step } else { cube }
}

/// A colour fit to a [`ColorDepth`].
pub fn fit(color: Color, depth: ColorDepth) -> Color {
    match (depth, color) {
        (ColorDepth::Ansi256, Color::Rgb(r, g, b)) => Color::Indexed(to_ansi256(r, g, b)),
        (_, other) => other,
    }
}

/// What a terminal can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorDepth {
    /// 24-bit colour.
    #[default]
    TrueColor,
    /// The xterm 256-colour palette.
    Ansi256,
}

/// The environment variables colour detection reads, gathered so
/// detection stays a pure function.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TermEnv {
    /// `COLORTERM`.
    pub colorterm: Option<String>,
    /// `TERM_PROGRAM`.
    pub term_program: Option<String>,
    /// Whether `KITTY_WINDOW_ID` is set.
    pub kitty: bool,
    /// Whether `ALACRITTY_SOCKET` is set.
    pub alacritty: bool,
    /// Whether `NO_COLOR` is set to something non-empty.
    pub no_color: bool,
}

impl ColorDepth {
    /// The depth for a setting of `auto`, `truecolor`/`24bit` or
    /// `256`/`ansi256`, with `auto` decided by the environment.
    ///
    /// `COLORTERM=truecolor|24bit` is the convention modern terminals
    /// follow. Apple's Terminal is the notable holdout: it accepts 24-bit
    /// sequences and renders them wrongly, so it always gets 256 colours.
    ///
    /// ```
    /// use cornichon::domain::color::{ColorDepth, TermEnv};
    ///
    /// let apple = TermEnv { term_program: Some("Apple_Terminal".into()), ..TermEnv::default() };
    /// assert_eq!(ColorDepth::resolve("auto", &apple), ColorDepth::Ansi256);
    /// assert_eq!(ColorDepth::resolve("truecolor", &apple), ColorDepth::TrueColor);
    /// ```
    pub fn resolve(setting: &str, env: &TermEnv) -> Self {
        match setting.trim().to_ascii_lowercase().as_str() {
            "truecolor" | "24bit" => return Self::TrueColor,
            "256" | "ansi256" => return Self::Ansi256,
            _ => {}
        }
        let program = env.term_program.as_deref().unwrap_or_default();
        let colorterm = env
            .colorterm
            .as_deref()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let declared = colorterm.contains("truecolor") || colorterm.contains("24bit");
        let known = matches!(
            program,
            "iTerm.app" | "WezTerm" | "ghostty" | "vscode" | "Hyper" | "Tabby" | "rio"
        ) || env.kitty
            || env.alacritty;
        if program != "Apple_Terminal" && (declared || known) {
            Self::TrueColor
        } else {
            Self::Ansi256
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gradient_starts_and_ends_on_its_stops() {
        let stops = [hex(0x00_00_00), hex(0xff_ff_ff)];
        assert_eq!(gradient(&stops, 0.0), hex(0x00_00_00));
        assert_eq!(gradient(&stops, 1.0), hex(0xff_ff_ff));
        assert_eq!(gradient(&stops, 0.5), hex(0x80_80_80));
        assert_eq!(gradient(&[], 0.5), Color::Reset);
    }

    #[test]
    fn mixing_clamps_its_amount() {
        let black = hex(0x00_00_00);
        let white = hex(0xff_ff_ff);
        assert_eq!(mix(black, white, -1.0), black);
        assert_eq!(mix(black, white, 9.0), white);
    }

    #[test]
    fn reset_snaps_rather_than_blends() {
        assert_eq!(mix(Color::Reset, hex(0x11_22_33), 0.2), Color::Reset);
        assert_eq!(mix(Color::Reset, hex(0x11_22_33), 0.8), hex(0x11_22_33));
    }

    #[test]
    fn pure_colours_land_on_the_cube_and_greys_on_the_ramp() {
        assert_eq!(to_ansi256(255, 0, 0), 196);
        assert_eq!(to_ansi256(0, 0, 0), 16);
        assert_eq!(to_ansi256(255, 255, 255), 231);
        assert_eq!(to_ansi256(128, 128, 128), 244);
    }

    #[test]
    fn ink_contrasts_with_its_background() {
        assert_eq!(ink_for(hex(0xff_ff_ff)), Color::Rgb(16, 16, 16));
        assert_eq!(ink_for(hex(0x00_00_00)), Color::Rgb(250, 250, 250));
    }

    #[test]
    fn colour_depth_follows_the_environment() {
        let modern = TermEnv {
            colorterm: Some("truecolor".into()),
            ..TermEnv::default()
        };
        assert_eq!(ColorDepth::resolve("auto", &modern), ColorDepth::TrueColor);
        assert_eq!(ColorDepth::resolve("256", &modern), ColorDepth::Ansi256);
        assert_eq!(
            ColorDepth::resolve("auto", &TermEnv::default()),
            ColorDepth::Ansi256
        );
        let kitty = TermEnv {
            kitty: true,
            ..TermEnv::default()
        };
        assert_eq!(ColorDepth::resolve("auto", &kitty), ColorDepth::TrueColor);
    }

    #[test]
    fn fitting_only_touches_rgb() {
        assert_eq!(
            fit(hex(0xff_00_00), ColorDepth::Ansi256),
            Color::Indexed(196)
        );
        assert_eq!(fit(Color::Red, ColorDepth::Ansi256), Color::Red);
        assert_eq!(
            fit(hex(0xff_00_00), ColorDepth::TrueColor),
            hex(0xff_00_00)
        );
    }
}
