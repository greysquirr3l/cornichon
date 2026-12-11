//! How much an interface moves, how dense it is, and the easing curves
//! that animations share.
//!
//! Animations in cornichon are pure functions of a time `t` in seconds, so
//! a frame can be redrawn at any moment and the same moment always looks
//! the same. [`Motion`] is the user's say in how much of that happens.

/// How much the interface moves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Motion {
    /// Ambient animation everywhere: flowing borders, shimmer, rain.
    #[default]
    Full,
    /// Transitions only; nothing moves while the screen is idle.
    Reduced,
    /// Nothing moves at all.
    Off,
}

impl Motion {
    /// Parse a setting. Anything unrecognised is [`Motion::Full`].
    ///
    /// ```
    /// use cornichon::domain::motion::Motion;
    ///
    /// assert_eq!(Motion::parse("Reduced"), Motion::Reduced);
    /// assert_eq!(Motion::parse("none"), Motion::Off);
    /// ```
    pub fn parse(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "reduced" | "minimal" | "low" => Self::Reduced,
            "off" | "none" | "false" | "0" => Self::Off,
            _ => Self::Full,
        }
    }

    /// The setting's name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Reduced => "reduced",
            Self::Off => "off",
        }
    }

    /// The next level, wrapping round.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Full => Self::Reduced,
            Self::Reduced => Self::Off,
            Self::Off => Self::Full,
        }
    }

    /// Whether idle animation runs.
    pub const fn ambient(self) -> bool {
        matches!(self, Self::Full)
    }

    /// Whether transitions run.
    pub const fn transitions(self) -> bool {
        !matches!(self, Self::Off)
    }
}

/// How much room a layout gives each item.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Density {
    /// Rounded bubbles and two-line rows.
    #[default]
    Cozy,
    /// Flat bubbles and one-line rows.
    Compact,
}

impl Density {
    /// Parse a setting. Anything but `compact` is [`Density::Cozy`].
    pub fn parse(value: &str) -> Self {
        if value.trim().eq_ignore_ascii_case("compact") {
            Self::Compact
        } else {
            Self::Cozy
        }
    }

    /// The other density.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Cozy => Self::Compact,
            Self::Compact => Self::Cozy,
        }
    }

    /// The setting's name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cozy => "cozy",
            Self::Compact => "compact",
        }
    }
}

/// Fast start, gentle landing.
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Gentle at both ends.
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0f32).mul_add(t, 2.0).powi(3) / 2.0
    }
}

/// A soft bright band: 1.0 at `center`, falling away over `spread`.
pub fn glow(x: f32, center: f32, spread: f32) -> f32 {
    let d = (x - center) / spread.max(f32::EPSILON);
    (-d * d).exp()
}

/// Where a sweeping highlight band sits at time `t`, in units of the
/// thing it sweeps across: it crosses, rests out of sight, then crosses
/// again.
pub fn sweep(t: f32, speed: f32) -> f32 {
    (t * speed).rem_euclid(1.8) - 0.4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_cycles_through_every_level() {
        assert_eq!(Motion::Full.next().next().next(), Motion::Full);
        assert_eq!(Motion::parse("anything"), Motion::Full);
        assert!(Motion::Full.ambient() && Motion::Full.transitions());
        assert!(!Motion::Reduced.ambient() && Motion::Reduced.transitions());
        assert!(!Motion::Off.transitions());
    }

    #[test]
    fn density_toggles() {
        assert_eq!(Density::parse("COMPACT"), Density::Compact);
        assert_eq!(Density::Cozy.toggle().toggle(), Density::Cozy);
    }

    #[test]
    fn easing_stays_in_range() {
        for i in 0_u8..=20 {
            let t = f32::from(i) / 10.0 - 0.5;
            assert!((0.0..=1.0).contains(&ease_out_cubic(t)));
            assert!((0.0..=1.0).contains(&ease_in_out(t)));
        }
        assert!((ease_in_out(1.0) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_glow_peaks_at_its_centre() {
        assert!((glow(0.5, 0.5, 0.1) - 1.0).abs() < f32::EPSILON);
        assert!(glow(0.9, 0.5, 0.1) < 0.01);
    }
}
