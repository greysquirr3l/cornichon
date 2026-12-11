//! Palettes: a complete visual identity for an application.
//!
//! A [`Theme`] colours one menu; a [`Palette`] colours a whole interface —
//! surfaces, text tiers, accents, status colours, a signature gradient, and
//! a set of colours to tell people apart. Six ship with the crate; a custom
//! one is a struct literal, usually starting from a bundled one:
//!
//! ```
//! use cornichon::domain::palette::{Palette, VENOM};
//! use cornichon::domain::color::hex;
//!
//! const MINE: Palette = Palette {
//!     name: "mine",
//!     accent: hex(0xff_66_00),
//!     ..VENOM
//! };
//! assert_eq!(MINE.name, "mine");
//! ```
//!
//! Palettes are written in 24-bit colour. On a terminal that cannot show
//! it, map the finished frame with
//! [`quantize`](crate::adapters::ratatui::paint::quantize).

use ratatui::style::Color;

use crate::domain::color::{gradient, hex, luminance, mix};
use crate::domain::theme::Theme;

/// A complete visual identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// What the palette is called, for settings and menus.
    pub name: &'static str,
    /// One line describing it.
    pub tagline: &'static str,
    /// Behind everything.
    pub bg: Color,
    /// The surface panes sit on.
    pub panel: Color,
    /// Selected rows, chips, raised surfaces.
    pub raised: Color,
    /// Borders and rules that are not in focus.
    pub line: Color,
    /// Primary text.
    pub text: Color,
    /// Secondary text.
    pub muted: Color,
    /// Tertiary text: hints, timestamps, placeholders.
    pub faint: Color,
    /// The main accent.
    pub accent: Color,
    /// The second accent, for highlights that should not compete.
    pub accent2: Color,
    /// The signature gradient: wordmarks, focused borders, rules.
    pub gradient: &'static [Color],
    /// Success.
    pub ok: Color,
    /// Caution.
    pub warn: Color,
    /// Failure and urgency.
    pub danger: Color,
    /// Neutral information.
    pub info: Color,
    /// Links.
    pub link: Color,
    /// Mentions and other "this is about you" highlights.
    pub mention: Color,
    /// Code text.
    pub code_fg: Color,
    /// Code background.
    pub code_bg: Color,
    /// Colours to tell people (or anything keyed by name) apart.
    pub people: &'static [Color],
    /// The colour for the user's own things.
    pub own: Color,
    /// One-cell glyphs for rain and decryption effects.
    pub rain: &'static str,
}

/// Half-width katakana and digits: one cell each, unmistakably "rain".
pub const KATAKANA: &str = "ｱｲｳｴｵｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾅﾆﾇﾈﾉﾊﾋﾌﾍﾎﾏﾐﾑﾒﾓﾔﾕﾖﾗﾘﾙﾚﾛﾜﾝ0123456789";

/// The film's rain: Latin glyphs, with a little half-width katakana.
///
/// The katakana are the classic rain, but a terminal whose font has none
/// of them falls back to another face, and the splash then looks
/// different on every machine. The mix keeps them to a minority, so the
/// fallback is seldom reached and the rain still reads as rain. Every
/// glyph here is one cell wide, and the Latin ones are in every font.
pub const FILM: &str = "0123456789:.=*+-<>|\"¦Zｳｼｽﾅﾐﾜ";

/// Venom green on jungle black.
pub const VENOM: Palette = Palette {
    name: "venom",
    tagline: "venom green on jungle black",
    bg: hex(0x0a_12_0e),
    panel: hex(0x0e_18_13),
    raised: hex(0x16_26_1d),
    line: hex(0x23_3d_2d),
    text: hex(0xdf_f5_e3),
    muted: hex(0x8f_b3_9a),
    faint: hex(0x4d_6b_57),
    accent: hex(0x7c_ff_4f),
    accent2: hex(0xff_d2_3f),
    gradient: &[
        hex(0x0f_8a_4a),
        hex(0x2f_d1_71),
        hex(0xa6_ff_4d),
        hex(0xff_d2_3f),
    ],
    ok: hex(0x4a_de_80),
    warn: hex(0xfb_bf_24),
    danger: hex(0xff_5d_73),
    info: hex(0x5e_c8_ff),
    link: hex(0x5e_c8_ff),
    mention: hex(0xff_d2_3f),
    code_fg: hex(0xc3_f5_84),
    code_bg: hex(0x13_24_1b),
    people: &[
        hex(0x5e_c8_ff),
        hex(0xff_b8_6b),
        hex(0xff_7a_b6),
        hex(0xc7_92_ea),
        hex(0x4f_e0_c0),
        hex(0xff_8a_65),
        hex(0x9c_dc_fe),
        hex(0xf7_8c_6c),
    ],
    own: hex(0xa6_ff_4d),
    rain: FILM,
};

/// Neon over a midnight grid.
pub const SYNTHWAVE: Palette = Palette {
    name: "synthwave",
    tagline: "neon over a midnight grid",
    bg: hex(0x10_08_1c),
    panel: hex(0x16_0b_27),
    raised: hex(0x25_12_40),
    line: hex(0x3b_1f_63),
    text: hex(0xf5_e9_ff),
    muted: hex(0xb5_9a_d8),
    faint: hex(0x6a_4f_91),
    accent: hex(0xff_3c_ac),
    accent2: hex(0x2b_d2_ff),
    gradient: &[
        hex(0xff_3c_ac),
        hex(0xc0_4b_d8),
        hex(0x78_4b_ff),
        hex(0x2b_d2_ff),
    ],
    ok: hex(0x72_f1_b8),
    warn: hex(0xfe_de_5d),
    danger: hex(0xfe_44_50),
    info: hex(0x36_f9_f6),
    link: hex(0x36_f9_f6),
    mention: hex(0xfe_de_5d),
    code_fg: hex(0x72_f1_b8),
    code_bg: hex(0x1f_10_36),
    people: &[
        hex(0x36_f9_f6),
        hex(0xfe_de_5d),
        hex(0xff_8b_39),
        hex(0x72_f1_b8),
        hex(0xc7_92_ea),
        hex(0xff_7e_db),
        hex(0x6f_c3_df),
        hex(0xf9_7e_72),
    ],
    own: hex(0xff_7e_db),
    rain: "░▒▓█▀▄■□▪▫◢◣◤◥",
};

/// Polar light on a deep night sky.
pub const AURORA: Palette = Palette {
    name: "aurora",
    tagline: "polar light on a deep night sky",
    bg: hex(0x08_0e_1c),
    panel: hex(0x0d_15_27),
    raised: hex(0x17_22_3b),
    line: hex(0x26_35_56),
    text: hex(0xe6_f0_ff),
    muted: hex(0x93_a4_c3),
    faint: hex(0x50_60_7f),
    accent: hex(0x64_ff_da),
    accent2: hex(0xb3_88_ff),
    gradient: &[
        hex(0x00_c9_a7),
        hex(0x64_ff_da),
        hex(0x82_aa_ff),
        hex(0xb3_88_ff),
        hex(0xff_80_bf),
    ],
    ok: hex(0x64_ff_da),
    warn: hex(0xff_cb_6b),
    danger: hex(0xff_53_70),
    info: hex(0x82_aa_ff),
    link: hex(0x82_aa_ff),
    mention: hex(0xff_cb_6b),
    code_fg: hex(0xc3_e8_8d),
    code_bg: hex(0x11_1b_31),
    people: &[
        hex(0x82_aa_ff),
        hex(0xff_cb_6b),
        hex(0xf0_71_78),
        hex(0xc7_92_ea),
        hex(0x89_dd_ff),
        hex(0xf7_8c_6c),
        hex(0xc3_e8_8d),
        hex(0xff_80_bf),
    ],
    own: hex(0x64_ff_da),
    rain: "·∙•◦○◌✦✧⋆",
};

/// A fire burning down to coals.
pub const EMBER: Palette = Palette {
    name: "ember",
    tagline: "a fire burning down to coals",
    bg: hex(0x12_0a_08),
    panel: hex(0x1a_0f_0c),
    raised: hex(0x2a_19_14),
    line: hex(0x4a_2a_1f),
    text: hex(0xff_ea_dd),
    muted: hex(0xc9_a0_8d),
    faint: hex(0x7a_55_46),
    accent: hex(0xff_6b_35),
    accent2: hex(0xff_d1_66),
    gradient: &[
        hex(0x9d_02_08),
        hex(0xdc_2f_02),
        hex(0xf4_8c_06),
        hex(0xff_d1_66),
    ],
    ok: hex(0xa7_c9_57),
    warn: hex(0xff_d1_66),
    danger: hex(0xff_4d_4d),
    info: hex(0x7e_c8_e3),
    link: hex(0x7e_c8_e3),
    mention: hex(0xff_d1_66),
    code_fg: hex(0xff_c0_8a),
    code_bg: hex(0x23_14_10),
    people: &[
        hex(0xff_d1_66),
        hex(0x7e_c8_e3),
        hex(0xe8_a0_bf),
        hex(0xa7_c9_57),
        hex(0xf4_a2_61),
        hex(0xd4_a5_ff),
        hex(0xff_9e_80),
        hex(0x9a_d1_d4),
    ],
    own: hex(0xff_6b_35),
    rain: "˙·∙•°˚*⁂",
};

/// Warm paper for bright rooms.
pub const DAYLIGHT: Palette = Palette {
    name: "daylight",
    tagline: "warm paper for bright rooms",
    bg: hex(0xf3_f0_e8),
    panel: hex(0xfb_f9_f3),
    raised: hex(0xe8_e3_d6),
    line: hex(0xcf_c8_b6),
    text: hex(0x1f_23_28),
    muted: hex(0x56_5f_6b),
    faint: hex(0x98_9f_a8),
    accent: hex(0x0a_7d_4f),
    accent2: hex(0xc2_41_0c),
    gradient: &[
        hex(0x06_5f_46),
        hex(0x0a_9d_6a),
        hex(0xd9_77_06),
        hex(0xc2_41_0c),
    ],
    ok: hex(0x15_80_3d),
    warn: hex(0xb4_53_09),
    danger: hex(0xbe_12_3c),
    info: hex(0x1d_4e_d8),
    link: hex(0x1d_4e_d8),
    mention: hex(0xb4_53_09),
    code_fg: hex(0x7c_2d_12),
    code_bg: hex(0xec_e6_d6),
    people: &[
        hex(0x1d_4e_d8),
        hex(0xb4_53_09),
        hex(0xbe_18_5d),
        hex(0x6d_28_d9),
        hex(0x0f_76_6e),
        hex(0xc2_41_0c),
        hex(0x1e_40_af),
        hex(0x9d_17_4d),
    ],
    own: hex(0x0a_7d_4f),
    rain: FILM,
};

/// No colour, all contrast — and what `NO_COLOR` should select.
pub const MONO: Palette = Palette {
    name: "mono",
    tagline: "no colour, all contrast",
    bg: Color::Reset,
    panel: Color::Reset,
    raised: hex(0x30_30_30),
    line: hex(0x58_58_58),
    text: hex(0xee_ee_ee),
    muted: hex(0xb0_b0_b0),
    faint: hex(0x80_80_80),
    accent: hex(0xff_ff_ff),
    accent2: hex(0xd0_d0_d0),
    gradient: &[hex(0x80_80_80), hex(0xff_ff_ff)],
    ok: hex(0xff_ff_ff),
    warn: hex(0xff_ff_ff),
    danger: hex(0xff_ff_ff),
    info: hex(0xd0_d0_d0),
    link: hex(0xff_ff_ff),
    mention: hex(0xff_ff_ff),
    code_fg: hex(0xee_ee_ee),
    code_bg: hex(0x26_26_26),
    people: &[hex(0xee_ee_ee)],
    own: hex(0xff_ff_ff),
    rain: "01",
};

/// Every bundled palette.
pub const PALETTES: [Palette; 6] = [VENOM, SYNTHWAVE, AURORA, EMBER, DAYLIGHT, MONO];

impl Default for Palette {
    fn default() -> Self {
        VENOM
    }
}

impl Palette {
    /// A palette from `set` by name, case-insensitively.
    ///
    /// ```
    /// use cornichon::domain::palette::{Palette, PALETTES};
    ///
    /// assert_eq!(Palette::named_in(&PALETTES, "AURORA").map(|p| p.name), Some("aurora"));
    /// ```
    pub fn named_in(set: &[Self], name: &str) -> Option<Self> {
        set.iter()
            .find(|p| p.name.eq_ignore_ascii_case(name.trim()))
            .copied()
    }

    /// The palette after this one in `set`, wrapping round. A palette that
    /// is not in `set` is followed by the first one.
    #[must_use]
    pub fn next_in(&self, set: &[Self]) -> Self {
        let index = set
            .iter()
            .position(|p| p.name == self.name)
            .map_or(0, |i| i + 1);
        set.get(index % set.len().max(1))
            .or_else(|| set.first())
            .copied()
            .unwrap_or(*self)
    }

    /// The gradient at `t` in `0.0..=1.0`.
    pub fn gradient_at(&self, t: f32) -> Color {
        gradient(self.gradient, t)
    }

    /// The gradient at any `t`, mirrored and wrapped so it can flow forever
    /// without a seam.
    pub fn cycle_at(&self, t: f32) -> Color {
        let t = t.rem_euclid(1.0);
        let folded = if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 };
        gradient(self.gradient, folded)
    }

    /// A stable colour for a key — a person, a channel, a file type.
    ///
    /// The hash is FNV-1a, so the same key gets the same colour in every
    /// run and on every machine.
    pub fn person(&self, key: &str) -> Color {
        let hash = key.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
        });
        let len = u64::try_from(self.people.len().max(1)).unwrap_or(1);
        usize::try_from(hash % len)
            .ok()
            .and_then(|i| self.people.get(i).copied())
            .unwrap_or(self.accent)
    }

    /// The panel tinted toward `color` by `amount`.
    pub fn tint(&self, color: Color, amount: f32) -> Color {
        mix(self.panel, color, amount)
    }

    /// Whether this is a light palette. A palette on the terminal's own
    /// background (`Reset`) counts as dark, as nearly every terminal is.
    pub fn is_light(&self) -> bool {
        self.bg != Color::Reset && luminance(self.bg) > 0.5
    }

    /// The brightest highlight that still reads on this palette.
    pub fn highlight(&self) -> Color {
        if self.is_light() {
            self.text
        } else {
            Color::Rgb(255, 255, 255)
        }
    }

    /// A menu [`Theme`] in this palette's colours, so the bundled menus
    /// match the rest of the interface.
    pub const fn menu_theme(&self) -> Theme {
        Theme {
            fg: self.text,
            fg_dim: self.muted,
            fg_muted: self.faint,
            accent: self.accent,
            border: self.accent,
            selected_bg: Some(self.raised),
            marker: "❯",
            marker_width: 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use unicode_width::UnicodeWidthChar;

    use super::*;

    #[test]
    fn a_cycle_has_no_seam() {
        assert_eq!(VENOM.cycle_at(0.0), VENOM.cycle_at(1.0));
        assert_eq!(VENOM.cycle_at(-0.25), VENOM.cycle_at(0.75));
    }

    #[test]
    fn every_palette_is_found_by_name_and_cycles_home() {
        for palette in PALETTES {
            assert_eq!(
                Palette::named_in(&PALETTES, &palette.name.to_uppercase()),
                Some(palette)
            );
        }
        let mut palette = VENOM;
        for _ in 0..PALETTES.len() {
            palette = palette.next_in(&PALETTES);
        }
        assert_eq!(palette, VENOM);
    }

    #[test]
    fn a_stranger_is_followed_by_the_first() {
        let custom = Palette {
            name: "custom",
            ..EMBER
        };
        assert_eq!(custom.next_in(&PALETTES), VENOM);
        assert_eq!(custom.next_in(&[]), custom);
    }

    #[test]
    fn rain_glyphs_are_one_cell_wide() {
        for palette in PALETTES {
            for ch in palette.rain.chars() {
                assert_eq!(ch.width(), Some(1), "{} rain glyph {ch:?}", palette.name);
            }
        }
    }

    #[test]
    fn the_film_mix_keeps_the_katakana_to_a_minority() {
        let katakana = FILM
            .chars()
            .filter(|ch| ('ｦ'..='ﾝ').contains(ch))
            .count();
        assert!(katakana * 3 < FILM.chars().count(), "the katakana are not a minority");
    }

    #[test]
    fn people_keep_their_colour() {
        assert_eq!(AURORA.person("ada"), AURORA.person("ada"));
        assert!(AURORA.people.contains(&AURORA.person("grace")));
    }

    #[test]
    fn only_daylight_is_light() {
        let light: Vec<&str> = PALETTES
            .iter()
            .filter(|p| p.is_light())
            .map(|p| p.name)
            .collect();
        assert_eq!(light, ["daylight"]);
    }

    #[test]
    fn the_menu_theme_uses_the_palette() {
        let theme = SYNTHWAVE.menu_theme();
        assert_eq!(theme.accent, SYNTHWAVE.accent);
        assert_eq!(theme.selected_bg, Some(SYNTHWAVE.raised));
    }
}
