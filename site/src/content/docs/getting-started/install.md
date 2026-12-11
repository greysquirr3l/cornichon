---
title: "Install"
description: "Add cornichon to your Cargo.toml and pick a theme."
sidebar:
  group: Getting started
  order: 2
---

Add cornichon to your `Cargo.toml`:

```toml
[dependencies]
cornichon = "0.2"
ratatui = "0.30"
crossterm = "0.29"
```

That's it. cornichon re-exports the `ratatui` / `crossterm` types it touches
(`KeyEvent`, `Buffer`, `Rect`, `Widget`) under [`cornichon::ports`] so you
don't need to write a separate `use ratatui::…` import for the common cases —
but if you'd rather name ratatui directly in your own code, both work.

## Feature flags

Feature flags are opt-in; nothing is on by default.

| Feature | Enables                                                   |
| ------- | --------------------------------------------------------- |
| `fx`    | `Transition` presets built on [tachyonfx]                 |
| `async` | `cornichon::ports::async_support` — an async-friendly event-loop helper built on `crossterm::event::EventStream` and `tokio::sync::mpsc::Receiver` |

```toml
[dependencies]
cornichon = { version = "0.2", features = ["fx"] }
```

[tachyonfx]: https://crates.io/crates/tachyonfx

## Versioning

cornichon follows [Semantic Versioning]. 0.x releases are allowed to break
the API between minor versions until 1.0 is cut. Once 1.0 ships, the
contract is:

- Patch versions: bug fixes only; no API changes.
- Minor versions: additive changes only; no breakage.
- Major versions: anything goes, but deprecations will be marked.

[Semantic Versioning]: https://semver.org/
[`cornichon::ports`]: https://docs.rs/cornichon/latest/cornichon/ports/index.html
