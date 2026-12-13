---
title: "Toolkit · Palettes and colour"
description: "Six complete palettes, gradients, per-person colours, and the 256-colour fallback."
sidebar:
  group: Toolkit
  order: 2
---

A `Theme` colours one menu. A `Palette` colours a whole interface:

| Field | Used for |
| --- | --- |
| `bg`, `panel`, `raised`, `line` | the background, pane surfaces, raised chips and selections, quiet borders |
| `text`, `muted`, `faint` | three tiers of text |
| `accent`, `accent2` | the main accent and a second that does not compete |
| `gradient` | the signature gradient: wordmarks, focused borders, rules |
| `ok`, `warn`, `danger`, `info` | status |
| `link`, `mention`, `code_fg`, `code_bg` | rich text |
| `people`, `own` | colours to tell people apart, and the user's own |
| `rain` | one-cell glyphs for rain and decryption effects |

## Bundled palettes

| Constant | Character |
| --- | --- |
| `VENOM` | venom green on jungle black |
| `SYNTHWAVE` | neon over a midnight grid |
| `AURORA` | polar light on a deep night sky |
| `EMBER` | a fire burning down to coals |
| `DAYLIGHT` | warm paper for bright rooms (the light one) |
| `MONO` | no colour, all contrast — what `NO_COLOR` should select |

`PALETTES` lists all six. `Palette::named_in(&PALETTES, "aurora")` finds one
by name, and `palette.next_in(&PALETTES)` cycles.

## Custom palettes

A palette is a struct literal, so a custom one usually starts from a bundled
one:

```rust
use cornichon::domain::color::hex;
use cornichon::domain::palette::{Palette, VENOM};

const MINE: Palette = Palette {
    name: "mine",
    accent: hex(0xff_66_00),
    ..VENOM
};
```

An application with its own set passes its own slice to `named_in` and
`next_in`.

## Working with colour

- `palette.gradient_at(t)` — the gradient at `t` in `0..=1`.
- `palette.cycle_at(t)` — the gradient mirrored and wrapped, for any `t`, so
  animated flows never show a seam.
- `palette.person(key)` — a stable colour for a person (FNV-1a, so the same
  name gets the same colour on every machine).
- `palette.tint(color, amount)` — the panel tinted toward a colour; this is
  how bubbles get their fill.
- `palette.menu_theme()` — a menu `Theme` in the palette's colours, so the
  bundled menus match.
- `color::mix`, `color::gradient`, `color::luminance`, `color::ink_for` — the
  arithmetic underneath.

## Terminals without 24-bit colour

Palettes are written in 24-bit colour. Detect what the terminal can do once:

```rust
use cornichon::ColorDepth;

let depth = ColorDepth::detect("auto"); // or "truecolor" / "256"
```

Detection trusts `COLORTERM`, recognises the common true-colour terminals,
and always gives Apple's Terminal 256 colours, since it accepts 24-bit
sequences and renders them wrongly. `ColorDepth::resolve` is the pure version,
taking a `TermEnv` you can build in tests.

Then make `quantize` the last thing in every frame:

```rust
cornichon::adapters::ratatui::paint::quantize(frame.buffer_mut(), area, depth);
```

It maps each 24-bit colour to the nearer of the xterm colour cube and grey
ramp, so gradients stay gradients.
