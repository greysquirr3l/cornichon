//! Reading the terminal's environment.
//!
//! Detection itself is pure ([`ColorDepth::resolve`]); this is the one place
//! that reads the process environment to feed it.

use crate::domain::color::{ColorDepth, TermEnv};

impl TermEnv {
    /// The current process's environment.
    pub fn current() -> Self {
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
        Self {
            colorterm: var("COLORTERM"),
            term_program: var("TERM_PROGRAM"),
            kitty: var("KITTY_WINDOW_ID").is_some(),
            alacritty: var("ALACRITTY_SOCKET").is_some(),
            no_color: var("NO_COLOR").is_some(),
        }
    }
}

impl ColorDepth {
    /// [`ColorDepth::resolve`] against the current process's environment.
    pub fn detect(setting: &str) -> Self {
        Self::resolve(setting, &TermEnv::current())
    }
}
