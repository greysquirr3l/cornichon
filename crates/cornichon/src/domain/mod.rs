//! Domain layer for the cornichon menu library.
//!
//! Contains pure value objects, enums, and primitives. Nothing in this module
//! (or its submodules) depends on `ratatui`, `crossterm`, or any other
//! infrastructure crate — that isolation is what lets the state machines in
//! [`crate::application`] be tested without a terminal.
//!
//! Following the collapsed-hexagonal layout standard
//! (`src/{domain,ports,application,adapters}`), the domain is the innermost
//! ring: no outward dependencies, only [`crate::ports`] for re-exports of
//! third-party types at the consumer-facing boundary.
//!
//! # Modules
//!
//! - [`item`]: [`MenuItem`](item::MenuItem) and [`AnnotatedItem`](item::AnnotatedItem) — parsed
//!   value objects built from raw `&str` input via [`TryFrom`].
//! - [`action`]: [`MenuAction`](action::MenuAction) — what a menu did in response to an event.
//! - [`theme`]: [`Theme`](theme::Theme) and the bundled `Claude`, `Codex`, `Grok` color sets.
//! - [`selection`]: [`Selection`](selection::Selection) — Copy cursor primitive shared by every menu.
//! - [`error`]: [`Error`](error::Error) — the single library-wide error type.
//!
//! The look-and-feel toolkit adds:
//!
//! - [`palette`]: [`Palette`](palette::Palette) — a whole interface's colours, six bundled.
//! - [`color`]: blending, gradients, brightness, and fitting colours to the terminal.
//! - [`motion`]: [`Motion`](motion::Motion), [`Density`](motion::Density) and easing curves.
//! - [`rich`]: HTML or plain text as styled lines that wrap without losing their styling.
//! - [`wordmark`]: a block-letter font for splash-screen logos.
//! - [`text`]: truncation and initials, measured in terminal cells.
//! - [`emoji`]: `:shortcode:` emoji.

pub mod action;
pub mod color;
pub mod emoji;
pub mod error;
pub mod forms;
pub mod item;
pub mod motion;
pub mod palette;
pub mod rich;
pub mod selection;
pub mod spinner;
pub mod text;
pub mod theme;
pub mod wordmark;

pub use action::MenuAction;
pub use error::{Error, Result};
pub use item::{AnnotatedItem, MenuItem};
pub use selection::Selection;
pub use spinner::{Cadence, SpinnerStyle, Tick, UnknownSpinnerError};
pub use color::{ColorDepth, TermEnv};
pub use motion::{Density, Motion};
pub use palette::{AURORA, DAYLIGHT, EMBER, MONO, PALETTES, Palette, SYNTHWAVE, VENOM};
pub use theme::{CLAUDE, CODEX, GROK, Theme};
pub use wordmark::Wordmark;
