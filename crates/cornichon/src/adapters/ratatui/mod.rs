//! ratatui adapter — `Widget` impls for each menu, and the look-and-feel
//! toolkit's rendering.
//!
//! Menus: consumers call `frame.render_widget(&menu, area)` and the
//! appropriate impl runs.
//!
//! Toolkit:
//!
//! - [`paint`]: gradient text, the flowing border, avatars, keycaps, the
//!   mode pill, skeletons, backdrop dimming and colour fitting.
//! - [`pane`]: [`Pane`](pane::Pane), the frame round a region.
//! - [`splash`]: [`Splash`](splash::Splash), an opening screen.
//! - [`toast`]: [`ToastView`](toast::ToastView), notifications.
//! - [`keysheet`]: [`KeySheet`](keysheet::KeySheet), a keyboard reference.
//! - [`bubble`]: [`Bubble`](bubble::Bubble), chat bubbles.
//! - [`rich`]: styling rich text with a palette.
//! - [`editor`]: [`EditorView`](editor::EditorView), the editor on screen.
//! - `transition` (feature `fx`): tachyonfx presets.

pub mod bubble;
pub mod choice;
pub mod common;
pub mod editor;
pub mod forms;
pub mod keysheet;
pub mod paint;
pub mod pane;
pub mod picker;
pub mod rich;
pub mod select;
pub mod shortcuts;
pub mod slash;
pub mod spinner;
pub mod splash;
pub mod toast;
#[cfg(feature = "fx")]
pub mod transition;
