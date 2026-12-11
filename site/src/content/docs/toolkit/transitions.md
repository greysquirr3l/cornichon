---
title: "Transitions"
description: "Transition presets on tachyonfx, behind the fx feature."
sidebar:
  group: Toolkit
  order: 6
---

Enable the `fx` feature:

```toml
[dependencies]
cornichon = { version = "…", features = ["fx"] }  # the release that has the toolkit
```

`Transition` gives five presets built on
[tachyonfx](https://github.com/ratatui/tachyonfx), each tuned for one moment
and drawn in the palette's colours:

| Preset | For | Effect |
| --- | --- | --- |
| `Reveal` | the interface appearing, after a splash | sweeps in from the left out of the background |
| `Switch` | new content in a pane | sweeps down from the top |
| `Open` | a modal | materialises out of noise |
| `Repaint` | a palette change | a wash of accent colour down the screen |
| `Flash` | confirming an action | a quick accent flash |

## Running them

Keep an `EffectManager` and the time of the last frame. Start transitions once
you know the area they cover, then process every frame after drawing:

```rust
use cornichon::adapters::ratatui::transition::{EffectManager, Transition};

let mut effects: EffectManager<&'static str> = EffectManager::default();

// when something happens:
Transition::Switch.start(&mut effects, &palette, pane_area);

// every frame, after drawing:
if effects.is_running() {
    effects.process_effects(elapsed.into(), frame.buffer_mut(), frame.area());
}
```

Each preset has its own key, so starting a `Switch` while one runs replaces it
rather than stacking them. While `effects.is_running()`, keep frames coming.

Check `motion.transitions()` before starting one: `Motion::Off` means none.
