//! [`ToastStack`]: short-lived notifications.
//!
//! The stack holds toasts and ages them; the
//! [`ToastView`](crate::adapters::ratatui::toast::ToastView) draws them,
//! sliding in and fading out. Time is always passed in, never read, so the
//! stack is deterministic under test.
//!
//! ```
//! use std::time::{Duration, Instant};
//! use cornichon::application::toast::{ToastKind, ToastStack};
//!
//! let now = Instant::now();
//! let mut stack = ToastStack::default();
//! stack.push(ToastKind::Success, "Saved", "all 3 files", now);
//! assert_eq!(stack.len(), 1);
//! stack.prune(now + Duration::from_secs(60));
//! assert!(stack.is_empty());
//! ```

use std::time::{Duration, Instant};

/// What a toast is about, which picks its colour, icon and lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToastKind {
    /// Neutral information.
    Info,
    /// Something worked.
    Success,
    /// Something failed. Stays up longest.
    Error,
    /// Someone said something.
    Message,
}

impl ToastKind {
    /// How long a toast of this kind stays up.
    pub const fn lifetime(self) -> Duration {
        match self {
            Self::Error => Duration::from_secs(7),
            Self::Message => Duration::from_secs(6),
            Self::Info | Self::Success => Duration::from_millis(3500),
        }
    }

    /// Its icon.
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Info => "◆",
            Self::Success => "✔",
            Self::Error => "✖",
            Self::Message => "✉",
        }
    }
}

/// One notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    /// What it is about.
    pub kind: ToastKind,
    /// The first line, in bold.
    pub title: String,
    /// The second line; may be empty.
    pub body: String,
    /// When it went up.
    pub born: Instant,
    /// How long it stays up.
    pub lifetime: Duration,
}

impl Toast {
    /// How far through its life it is at `now`, from `0.0` to `1.0` and
    /// beyond once it has expired.
    pub fn age(&self, now: Instant) -> f32 {
        now.saturating_duration_since(self.born).as_secs_f32()
            / self.lifetime.as_secs_f32().max(0.001)
    }

    /// How long it has been up at `now`.
    pub fn lived(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.born)
    }
}

/// The toasts on screen, oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastStack {
    toasts: Vec<Toast>,
    max: usize,
}

impl Default for ToastStack {
    fn default() -> Self {
        Self::with_capacity(4)
    }
}

impl ToastStack {
    /// A stack that shows at most `max` toasts, dropping the oldest.
    pub fn with_capacity(max: usize) -> Self {
        Self {
            toasts: Vec::new(),
            max: max.max(1),
        }
    }

    /// Put up a toast at `now`.
    pub fn push(
        &mut self,
        kind: ToastKind,
        title: impl Into<String>,
        body: impl Into<String>,
        now: Instant,
    ) {
        self.toasts.push(Toast {
            kind,
            title: title.into(),
            body: body.into(),
            born: now,
            lifetime: kind.lifetime(),
        });
        let excess = self.toasts.len().saturating_sub(self.max);
        self.toasts.drain(..excess);
    }

    /// Drop the toasts that have expired at `now`.
    pub fn prune(&mut self, now: Instant) {
        self.toasts.retain(|t| t.age(now) < 1.0);
    }

    /// The toasts, oldest first.
    pub fn toasts(&self) -> &[Toast] {
        &self.toasts
    }

    /// The toasts, for adjusting one in place.
    pub fn toasts_mut(&mut self) -> &mut [Toast] {
        &mut self.toasts
    }

    /// How many are up.
    pub const fn len(&self) -> usize {
        self.toasts.len()
    }

    /// Whether none are up.
    pub const fn is_empty(&self) -> bool {
        self.toasts.is_empty()
    }

    /// Take them all down.
    pub fn clear(&mut self) {
        self.toasts.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stack_is_capped_and_keeps_the_newest() {
        let now = Instant::now();
        let mut stack = ToastStack::default();
        for i in 0..10 {
            stack.push(ToastKind::Info, format!("t{i}"), "", now);
        }
        assert_eq!(stack.len(), 4);
        assert_eq!(stack.toasts().first().map(|t| t.title.as_str()), Some("t6"));
    }

    #[test]
    fn errors_outlive_information() {
        let now = Instant::now();
        let mut stack = ToastStack::default();
        stack.push(ToastKind::Info, "info", "", now);
        stack.push(ToastKind::Error, "error", "", now);
        stack.prune(now + Duration::from_secs(5));
        let left: Vec<&str> = stack.toasts().iter().map(|t| t.title.as_str()).collect();
        assert_eq!(left, ["error"]);
    }

    #[test]
    fn age_runs_from_zero_to_one() {
        let now = Instant::now();
        let toast = Toast {
            kind: ToastKind::Info,
            title: String::new(),
            body: String::new(),
            born: now,
            lifetime: Duration::from_secs(2),
        };
        assert!(toast.age(now).abs() < f32::EPSILON);
        assert!((toast.age(now + Duration::from_secs(1)) - 0.5).abs() < 0.01);
    }
}
