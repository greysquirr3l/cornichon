//! [`Transition`]: ready-made [tachyonfx] effects in a palette's colours.
//!
//! Enabled by the `fx` feature. Each preset is tuned for one moment —
//! revealing an interface, switching content, opening a modal, changing
//! palette, confirming an action — and keyed, so starting one cancels the
//! last of its kind in an [`EffectManager`].
//!
//! ```
//! use cornichon::adapters::ratatui::transition::{EffectManager, Transition};
//! use cornichon::domain::palette::VENOM;
//! use ratatui::layout::Rect;
//!
//! let mut effects: EffectManager<&'static str> = EffectManager::default();
//! Transition::Open.start(&mut effects, &VENOM, Rect::new(10, 5, 40, 12));
//! assert!(effects.is_running());
//! ```
//!
//! [tachyonfx]: https://github.com/ratatui/tachyonfx

use ratatui::layout::Rect;
pub use tachyonfx::{Effect, EffectManager};
use tachyonfx::{Interpolation, Motion as Sweep, fx};

use crate::domain::palette::Palette;

/// A transition preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Transition {
    /// The whole interface sweeping in from the left, out of the
    /// background — after a splash screen, say.
    Reveal,
    /// New content in a pane, sweeping down from the top.
    Switch,
    /// A modal materialising out of noise.
    Open,
    /// A wash of accent colour across the screen, for a palette change.
    Repaint,
    /// A quick accent flash, to confirm an action.
    Flash,
}

impl Transition {
    /// Its key in an [`EffectManager`].
    pub const fn key(self) -> &'static str {
        match self {
            Self::Reveal => "cornichon.reveal",
            Self::Switch => "cornichon.switch",
            Self::Open => "cornichon.open",
            Self::Repaint => "cornichon.repaint",
            Self::Flash => "cornichon.flash",
        }
    }

    /// The effect, covering `area`.
    pub fn effect(self, palette: &Palette, area: Rect) -> Effect {
        let effect = match self {
            Self::Reveal => fx::sweep_in(
                Sweep::LeftToRight,
                40,
                12,
                palette.bg,
                (900, Interpolation::QuadOut),
            ),
            Self::Switch => fx::sweep_in(
                Sweep::UpToDown,
                10,
                3,
                palette.panel,
                (260, Interpolation::QuadOut),
            ),
            Self::Open => fx::coalesce((320, Interpolation::QuadOut)),
            Self::Repaint => fx::sweep_in(
                Sweep::UpToDown,
                24,
                8,
                palette.accent,
                (700, Interpolation::CubicOut),
            ),
            Self::Flash => fx::fade_from(
                palette.accent,
                palette.accent,
                (380, Interpolation::QuadOut),
            ),
        };
        effect.with_area(area)
    }

    /// Start it in `manager`, replacing any running one of the same kind.
    pub fn start(self, manager: &mut EffectManager<&'static str>, palette: &Palette, area: Rect) {
        manager.add_unique_effect(self.key(), self.effect(palette, area));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ratatui::buffer::Buffer;

    use super::*;
    use crate::domain::palette::AURORA;

    #[test]
    fn every_preset_runs_to_completion() {
        let area = Rect::new(0, 0, 30, 10);
        for transition in [
            Transition::Reveal,
            Transition::Switch,
            Transition::Open,
            Transition::Repaint,
            Transition::Flash,
        ] {
            let mut manager: EffectManager<&'static str> = EffectManager::default();
            transition.start(&mut manager, &AURORA, area);
            let mut buf = Buffer::empty(area);
            manager.process_effects(Duration::from_millis(16).into(), &mut buf, area);
            assert!(manager.is_running(), "{transition:?} ended at once");
            manager.process_effects(Duration::from_secs(5).into(), &mut buf, area);
            manager.process_effects(Duration::from_millis(16).into(), &mut buf, area);
            assert!(!manager.is_running(), "{transition:?} never ended");
        }
    }
}
