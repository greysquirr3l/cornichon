---
title: "Changelog"
description: "Release notes for cornichon."
sidebar:
  group: Appendices
  order: 2
---

All notable changes to cornichon are documented here. The format is
based on [Keep a Changelog], and cornichon adheres to [Semantic
Versioning].

[Keep a Changelog]: https://keepachangelog.com/
[Semantic Versioning]: https://semver.org/

## [Unreleased]

## [0.2.1] — 2026-12-30

The toast grows to fit what it has to say, and the mdBook is gone: the
Starlight site is the only documentation surface there is.

### Changed

- The splash's rain draws mostly from Latin glyphs, with the half-width
  katakana kept to a minority. A terminal whose font has none of them
  falls back to another face for them, so the splash looked different
  on every machine. The Latin glyphs are in every font.
- **The mdBook is retired.** The Starlight site at
  <https://greysquirr3l.github.io/cornichon/> is the only published
  documentation surface. The `book/` tree, the mdBook build workflow, the
  `tools/mdbook` wrapper, and the script that copied the book's chapters
  into the site are all gone; the pages under
  `site/src/content/docs/` are edited directly now.
- `CHANGELOG.md` is a real file again, rather than a symlink into the
  deleted book tree.

### Added

- `domain::text::wrap` breaks a text into lines of a given number of
  cells, for the places that need a paragraph rather than a single line.

### Fixed

- A toast body is wrapped, not cut. A message longer than the toast
  width was cut short with an ellipsis, so an error could not be read.
  The body now takes as many lines as it needs, and the toast grows to
  fit it.

## [0.2.0] — 2026-12-11

cornichon grows from a menu library into a terminal-UI toolkit.

### Added

- **Toolkit** — the look and feel of a whole interface, lifted from
  [boomslang](https://github.com/greysquirr3l/boomslang).
  - `Palette` with six bundled palettes (`VENOM`, `SYNTHWAVE`, `AURORA`,
    `EMBER`, `DAYLIGHT`, `MONO`), per-person colours, tints, and
    `menu_theme()` to dress the menus to match.
  - Colour arithmetic (`mix`, `gradient`, `luminance`, `ink_for`) and
    `ColorDepth` detection with a 256-colour fallback (`paint::quantize`).
  - `Motion` (full / reduced / off), `Density` (cozy / compact) and easing
    curves; every animation is a pure function of time.
  - `Pane`, `Splash` (with the `Wordmark` block font, A–Z and 0–9),
    `ToastStack` + `ToastView`, `KeySheet`, `Bubble`, `EditorView`.
  - `paint`: gradient text, the flowing focus border, avatars, keycaps, the
    mode pill, skeleton bars, backdrop dimming.
  - Rich text: HTML or plain text to styled lines that wrap without losing
    their marks (`domain::rich`, `adapters::ratatui::rich`).
  - `TextEditor`, a multi-line editor whose `update` is total, with
    `:shortcode:` emoji.
  - `Transition` presets on tachyonfx, behind the new `fx` feature.
  - `cornichon-showcase`, a demo of all of it.
  - A Toolkit part in the book.
- **Docs site** — an Astro site under `site/`, with a script that migrates
  the mdBook chapters into it.
- **`SECURITY.md`** — supported versions, private reporting, and the
  library's security posture.

### Changed

- The crate description now covers the toolkit as well as the menus.
- New dependencies: `unicode-width` 0.2 (always on, for cell-accurate
  wrapping) and `tachyonfx` 0.25 (optional, only with `fx`, default
  features off).
- The install docs list the feature flags instead of saying there are none.
- **Dependencies** — updated the development dependency `criterion` from
  `0.5` to `0.8` and refreshed `Cargo.lock`. Criterion 0.8 deprecates
  `criterion::black_box` in favour of `std::hint::black_box`; the
  benchmark harness now imports the latter.
- **Lint profile** — the strict clippy profile moved from the `cargo l`
  alias in `.cargo/config.toml` to the `[workspace.lints]` table in the
  root `Cargo.toml`. Cargo appends user-supplied arguments *after* an
  alias body, so the previous `--`-separated alias turned any trailing
  argument (`-p cornichon`, `--workspace --all-targets`) into a rustc
  flag. With the profile in the manifest, `cargo l`, `cargo l -p
  cornichon`, and `cargo l --workspace --all-targets` all work.
- **Dependencies** — `serde_json` 1.0.151 → 1.0.157 (RUSTSEC-2026-0649,
  RUSTSEC-2026-0650, RUSTSEC-2026-0659), `serde`/`serde_core`/
  `serde_derive` 1.0.229 → 1.0.230 and `pin-project-lite` 0.2.17 →
  0.2.19, clearing the yanked versions and the advisories that
  `cargo deny --all-features check` flagged. All of these sit on
  dev-dependency paths through `criterion`; the published crate does
  not depend on them.
- **Formatting** — `cargo fmt --all` applied across the toolkit code,
  which had never been through a `cargo fmt --check` gate.

### Fixed

- `Duration::from_secs(60)` in the spinner saturation test is now
  `Duration::from_mins(1)`, satisfying `clippy::duration_suboptimal_units`
  on Rust 1.96.0 (the toolchain CI pins).
- The `cargo l` alias no longer fails with `error: Unrecognized option`
  when given package-selection arguments.
- The `book` workflow's `environment` key moved from the workflow level to
  the `deploy` job. GitHub's workflow parser rejects a workflow-level
  `environment` (`Unexpected value 'environment'`), so the job was never
  created and every book run failed with zero jobs. The pinned mdbook is
  also updated from 0.4.40 to 0.5.4, and the install step now verifies
  the download's sha256 as its comment always claimed.
- **Rustdoc** — 31 intra-doc links fixed, so `cargo doc --no-deps
  --document-private-items` is clean again. Most pointed at names that
  had since changed: `PickerMenu` is now `ProjectPicker`,
  `Selection::clamp` is `clamp_to`, `TextInput::insert_char` is
  `insert`, `TermEnv::current` lives in `domain::color` rather than
  `ports`, and the dispatch entry points are the `dispatch` function
  and the `MenuDispatch` trait, not a `Menu` type. The rest were
  redundant explicit link targets.
- **`thiserror::Error` import** — the derive is now fully qualified, so
  it no longer shadows the library's own `Error` enum in the module
  namespace.

### Removed

- The redundant `package.homepage` metadata field, which Cargo reports as
  duplicating `package.repository`.

### Security

- No advisories. The library still has no `unsafe` code, no filesystem,
  network or process access, and reads only the terminal-detection
  environment variables (`COLORTERM`, `TERM_PROGRAM`, `KITTY_WINDOW_ID`,
  `ALACRITTY_SOCKET`, `NO_COLOR`).
- `domain::rich` decodes numeric HTML entities, so untrusted input can carry
  control characters through to the `Seg` text. The ratatui adapters drop
  them when writing to the buffer. If you print `domain::rich` output some
  other way, strip control characters first. See `SECURITY.md`.

## [0.1.0] — 2026-08-31

The first public release.

> See the [Roadmap](./roadmap) for the 15 milestones closed in
> this release, grouped by area.

### Added

Grouped by area; full history of these items is in the
[Roadmap](./roadmap).

- **Menus**
  - `SlashMenu` — filterable `/command` palette with type-to-filter
    semantics, arrow + wrap navigation, hotkey support, and the Claude
    default command list (`/agents`, `/clear`, `/compact`, `/init`,
    `/model`, `/review`).
  - `SelectMenu` — single-select list with title, items, hotkey jumps,
    and a `query` / `filtered` / `filtered_indices` substring filter
    (hotkey priority over filter typing).
  - `PermissionPrompt` — Claude Code's "Do you want to proceed?"
    three-option chooser with pre-attached `1`/`2`/`3` hotkeys.
  - `ProjectPicker` — Grok's project-directory chooser with a
    trailing "custom" option that returns `MenuAction::Activated` so
    callers can switch to free-text input.
  - `ShortcutsModal` — Grok's Ctrl+x keyboard-shortcuts modal:
    categorized, expandable, two-stage Esc dismissal.
- **Interactivity**
  - `MenuDispatch` trait + `MenuEvent` enum unifying keyboard and mouse
    input; `dispatch(MenuEvent)` is the single entry point on every
    menu.
  - `show_scrollbar(&self) -> bool` and `show_scrollbar(self, on) -> Self`
    on each menu so callers can toggle the visible scrollbar without
    touching internal layout.
- **Spinners**
  - 61 `SpinnerStyle` variants across dots (braille), line, geometry,
    toggle, bouncing, pulse, noise, emoji, and special — names
    match [cli-spinners](https://github.com/sindresorhus/cli-spinners).
  - `Cadence` (ms-per-frame) with `FAST`/`NORMAL`/`SLOW` presets.
  - `Tick` (`Copy` monotonic counter).
  - `Spinner` state machine with `tick_at(Duration)` for clock-driven
    animation and `advance(Duration)` for delta-driven animation.
  - `TryFrom<&str>` / `TryFrom<String>` for spinner name → variant lookup.
  - `Spinner::with_frames(&[&str])` builder to override the default frame
    sequence for any style.
- **Forms**
  - `TextInput`, `Checkbox`, and `RadioGroup` in
    `cornichon::domain::forms`, each with a uniform `update()` /
    `apply()` API and a shared `apply_event` helper that adapts
    `MenuEvent` into per-widget key events. `Widget for &Type` impls in
    `adapters::ratatui::forms`.
- **Async** (opt-in, `--features async`)
  - `cornichon::ports::async_support::drive_until_action` — drive a
    menu's update loop from any async event source
    (`crossterm::event::EventStream`, `tokio::sync::mpsc::Receiver`,
    etc.) and resolve on the first non-`None` `MenuAction`.
  - No runtime dependency added; the feature only re-exports helpers.
- **Themes**
  - `CLAUDE`, `CODEX`, `GROK` consts from the brainless registry
    captures.
  - `Theme::default()` returns `CLAUDE`.
  - `Theme::from_env(var_name)` / `from_env_or(var_name, default)` /
    `lookup(name)` / `names()` / `all()` for runtime theme selection
    from an env var (e.g. `CORNICHON_THEME=grok`).
- **Other**
  - `cornichon::ports` — re-exports for `ratatui::Buffer`, `Rect`,
    `Style`, `Widget` and `crossterm::event::{KeyCode, KeyEvent,
KeyModifiers}` so consumers don't need a direct ratatui/crossterm
    dependency for the common types.
  - `cornichon::prelude` — one-stop `use` for everything you'd usually need.
- **Documentation**
  - Widget cookbook at `book/src/contributing/cookbook.md` — authoring
    a new menu end-to-end (domain item → state machine → `Widget for
&Menu` → render tests).
  - `book/src/contributing/stateful.md` — why cornichon deliberately
    diverges from `ratatui::StatefulWidget` (menus own their state and
    render via `frame.render_widget_ref(&menu, area)`).
  - `cargo doc --no-deps --document-private-items` is clean — every
    public item carries a `///` rustdoc block with at least one runnable
    example, and `use_self` / import-path lints pass.
- **Examples** (5 runnable bins)
  - `cornichon-slash` — slash-command palette demo
  - `cornichon-choice` — yes/no approval prompt
  - `cornichon-picker` — project picker with custom option
  - `cornichon-shortcuts` — categorized help modal
  - `cornichon-spinner` — 16 spinner styles animating concurrently

### Standards compliance

Per the project-level standards file at `AGENTS.md`:

- ✅ `src/{domain,ports,application,adapters}` internal layout
- ✅ `TryFrom<&str>` parsing at every boundary
- ✅ Total `update()` semantics; no `Result` returns on the update path
- ✅ Newtypes around `Copy` primitives are themselves `Copy`
- ✅ `const fn` where feasible (with `#[expect]` annotations for the
  Rust 1.98 not-yet-const-stable `Index`/`Ord`/`PartialEq` blockers)
- ✅ No `#[allow(clippy::…)]` suppressions anywhere
- ✅ No `.unwrap()` / `.expect()` / `.panic!()` — even in tests
- ✅ `indexing_slicing`-safe iteration throughout
- ✅ Public API surface (re-exports, prelude, doctest examples)
- ✅ Rust 1.96 / edition 2024
- ✅ Pure-domain state machines, no `Instant::now` inside the library

[Unreleased]: #unreleased
[0.2.1]: #021--2026-12-30
[0.2.0]: #020--2026-12-11
[0.1.0]: #010--2026-08-31
