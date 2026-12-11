# cornichon

[![CI](https://github.com/greysquirr3l/cornichon/actions/workflows/ci.yml/badge.svg)](https://github.com/greysquirr3l/cornichon/actions/workflows/ci.yml)
[![docs.rs](https://img.shields.io/docsrs/cornichon)](https://docs.rs/cornichon)
[![Crates.io](https://img.shields.io/crates/v/cornichon)](https://crates.io/crates/cornichon)
[![License: MIT](https://img.shields.io/crates/l/cornichon)](LICENSE)
[![Rust 1.96+](https://img.shields.io/badge/rust-1.96%2B-blue)](https://www.rust-lang.org)

> A beautiful, flexible terminal UI toolkit for Rust and [`ratatui`]: palettes,
> motion, splash screens, toasts, chat bubbles, rich text and an editor — plus
> the menu patterns of Claude Code, Codex and Grok.

cornichon packages **three surfaces** behind a single dependency:

| Surface      | Widgets / Styles                                                                               |
| ------------ | ---------------------------------------------------------------------------------------------- |
| **Toolkit**  | `Palette` ×6, `Pane`, `Splash`, `ToastView`, `KeySheet`, `Bubble`, `TextEditor`, rich text, gradients, transitions |
| **Menus**    | `SlashMenu`, `SelectMenu`, `PermissionPrompt`, `ProjectPicker`, `ShortcutsModal`               |
| **Spinners** | 61 deterministic animation styles across dots, line, geometry, toggle, bounce, pulse, emoji, … |

Both surfaces integrate with [`ratatui`] via the standard
`frame.render_widget(&menu_or_spinner, area)` call. Consumers don't need to
learn a new widget trait — cornichon implements `Widget` for `&Menu` and
`&Spinner`, so the existing ratatui render loop works unchanged.

The visual designs are taken from the [`brainless`] shadcn/ui registry
(the Claude / Codex / Grok UIs). Three themes ship with the crate as
[`CLAUDE`], [`CODEX`], and [`GROK`]; custom themes are plain struct literals.

```text
┌──────────────────────────────────────────┐
│ > /clear     Clear conversation history  │  ← SlashMenu (Claude theme)
│   /compact   Summarize the conversation  │
│   /init      Initialize a CLAUDE.md      │
└──────────────────────────────────────────┘
   ⠋ spinning… 5h ago          ← ProjectPicker (Grok theme)
```

[`brainless`]: https://brainless.swerdlow.dev
[`ratatui`]: https://ratatui.rs
[`CLAUDE`]: https://docs.rs/cornichon/latest/cornichon/constant.CLAUDE.html
[`CODEX`]: https://docs.rs/cornichon/latest/cornichon/constant.CODEX.html
[`GROK`]: https://docs.rs/cornichon/latest/cornichon/constant.GROK.html

---

## Quickstart

A working `SlashMenu` in ~30 lines of ratatui wiring, end-to-end.

```rust,no_run
use cornichon::prelude::*;
use cornichon::ports::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::CrosstermBackend, widgets::Widget};

fn main() -> Result<(), cornichon::Error> {
    let mut menu = SlashMenu::with_defaults()?;

    // In a real app, drive this from your event loop:
    let event = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    let action = menu.update(event);
    assert!(matches!(action, MenuAction::Selected(_) | MenuAction::None));
    Ok(())
}
```

The full event-loop wiring (terminal setup, raw mode, alt-screen, render) is
in the docs — see **[Quickstart](https://greysquirr3l.github.io/cornichon/getting-started/quickstart/)** for a
complete ~50-line example. The only "cornichon" lines you'll ever write are
`with_defaults()` / `menu.update(key)`; everything else is stock ratatui +
crossterm. cornichon is a widget library, not a framework.

---

## Install

```toml
[dependencies]
cornichon = "0.2"
ratatui = "0.30"
crossterm = "0.29"
```

cornichon re-exports the `ratatui` / `crossterm` types it touches (`KeyEvent`,
`Buffer`, `Rect`, `Widget`) under [`cornichon::ports`] so you don't need a
separate `use ratatui::…` for the common cases — but if you'd rather name
ratatui directly in your own code, both work.

Feature flags are opt-in; nothing is on by default.

| Feature | Enables                                                     |
| ------- | ----------------------------------------------------------- |
| `fx`    | `Transition` presets built on [tachyonfx](https://crates.io/crates/tachyonfx) |
| `async` | `cornichon::ports::async_support` — an async-friendly event-loop helper built on `crossterm::event::EventStream` and `tokio::sync::mpsc::Receiver` |

```toml
cornichon = { version = "0.2", features = ["fx", "async"] }
```

Additional opt-in features (themed bundles, etc.) will land the same way —
never default-on.

[`cornichon::ports`]: https://docs.rs/cornichon/latest/cornichon/ports/index.html

---

## Examples

Every widget ships with a runnable demo. From the repo root:

```bash
cargo run -p cornichon-slash       # SlashMenu
cargo run -p cornichon-choice      # PermissionPrompt
cargo run -p cornichon-picker      # ProjectPicker with trailing "custom"
cargo run -p cornichon-shortcuts   # ShortcutsModal
cargo run -p cornichon-spinner     # 16 spinner styles animating at once
cargo run -p cornichon-showcase    # the whole toolkit in one small app
```

Press <kbd>q</kbd> or <kbd>Esc</kbd> in any demo to quit.

---

## Toolkit

Everything around the menus that makes a terminal interface feel designed:

- **Palettes.** Six complete palettes — `VENOM`, `SYNTHWAVE`, `AURORA`,
  `EMBER`, `DAYLIGHT`, `MONO` — each with surfaces, three text tiers, accents,
  status colours, a signature gradient and colours to tell people apart.
  Custom ones are struct literals. 24-bit colour is mapped onto the
  256-colour palette for terminals that need it.
- **Motion.** Every animation is a pure function of time, and `Motion`
  (full / reduced / off) is the user's say in how much moves.
- **Widgets.** `Pane` with gradient titles and a border that flows round the
  focused one; `Splash` with a block-letter wordmark (A–Z, 0–9) that decrypts
  out of glyph rain; `ToastView`; `KeySheet`; chat `Bubble`s with rounded
  caps; avatars, keycaps, mode pills and skeleton loaders.
- **Text.** Rich text from HTML that wraps without losing its styling, and a
  `TextEditor` whose `update` is total, like a menu's, with `:shortcode:`
  emoji.
- **Transitions.** Five [tachyonfx] presets behind the `fx` feature.

```rust,ignore
use cornichon::adapters::ratatui::{pane::Pane, paint::flow_border, splash::Splash};
use cornichon::prelude::*;

let palette = AURORA;
frame.render_widget(Pane::new(&palette, "Inbox").focused(true).block(), area);
flow_border(frame.buffer_mut(), area, &palette, t, 1.0);
```

See the [Toolkit chapters](https://greysquirr3l.github.io/cornichon/toolkit/overview/) of the documentation site.
[boomslang](https://github.com/greysquirr3l/boomslang), a terminal client for
Microsoft Teams, is built on it.

[tachyonfx]: https://github.com/ratatui/tachyonfx

---

## Design philosophy

> **Be a tiny, boring, well-typed piece of infrastructure that solves one thing well.**

1. **Pure-domain state machines, framework-agnostic rendering.** Every menu's
   `update()` returns a `MenuAction` enum. The state machine has zero
   knowledge of `ratatui`. Renderers live in `adapters/` and are replaceable.

2. **Total `update()` semantics.** Every key event returns a `MenuAction`.
   Invalid events are `MenuAction::None`, not `Err`. Menus can never enter
   an "invalid" state — they always have a valid cursor and always have
   something to draw.

3. **Parse, don't validate.** Raw `&str` input is funneled through
   `TryFrom<(&str, &str)>` on `MenuItem` / `AnnotatedItem` at construction
   time. After construction, those types are invariant-carrying — empty
   names, newlines-in-names, etc. are _unrepresentable_.

4. **Standards-compliant Rust.** No `.unwrap()` / `.expect()` / `panic!()` —
   even in tests. Newtypes wrapping `Copy` primitives are themselves `Copy`.
   `#[expect(...)]` over `#[allow(...)]`. `const fn` wherever feasible. The
   internal layout is the standard
   `src/{domain,ports,application,adapters}`.

5. **No runtime dependencies beyond ratatui + crossterm.** No `Instant::now()`
   inside the library, no background threads. Spinners are deterministic —
   the caller's event loop drives the ticks. (The opt-in `async` feature
   adds async event-stream helpers; see [Install](#install).)

---

## Architecture

Four-layer hexagonal layout — domain is the innermost ring, free of
infrastructure; application holds the state machines; adapters wrap
external systems (here: ratatui).

```
crates/cornichon/src/
├── domain/         # pure value objects, enums, errors (no ratatui, no crossterm)
│   ├── item.rs     # MenuItem, AnnotatedItem  (TryFrom<(&str, &str)>)
│   ├── action.rs   # MenuAction
│   ├── theme.rs    # Theme + CLAUDE / CODEX / GROK consts
│   ├── error.rs    # thiserror Error enum
│   └── selection.rs # Selection (Copy cursor primitive)
├── application/    # state machines, use-case logic
│   └── menu/       # one module per widget: slash, select, choice, picker, shortcuts
├── ports/          # consumer-facing type re-exports (KeyEvent, Buffer, Rect, …)
└── adapters/
    └── ratatui/    # WidgetRef impls for each menu
```

Per the pragmatic trait-split decision, cornichon depends on `ratatui`
and `crossterm` directly. The "ports" are _type re-exports_ in
`src/ports/` — `crossterm::event::KeyEvent` is re-exported as
`cornichon::ports::KeyEvent`. Each menu implements
`ratatui::widgets::WidgetRef` so the standard `frame.render_widget_ref(&menu, area)`
call works without consumers naming ratatui types.

See **[Architecture](https://greysquirr3l.github.io/cornichon/architecture/)** for the full design notes.

---

## Documentation

- 📖 **[Documentation site](https://greysquirr3l.github.io/cornichon/)** — tutorials, per-widget references,
  theme gallery, spinner style catalog (61 styles).
- 🦀 **[docs.rs/cornichon](https://docs.rs/cornichon)** — API reference.
- 📚 **[Examples](#examples)** — six runnable demos — one per widget,
  the spinner showcase, and the toolkit showcase.

---

## Project

- **Maintainer:** greysquirr3l
- **Languages:** Rust (1.96 stable, edition 2024)
- **License:** MIT
- **Security:** see [`SECURITY.md`](SECURITY.md) for supported versions and
  how to report a vulnerability privately.
- **CI:** `cargo l --workspace --all-targets` + `cargo test --workspace` +
  `cargo deny check` on every PR.

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for the widget cookbook
(how to add a new menu end-to-end across the four layers).
