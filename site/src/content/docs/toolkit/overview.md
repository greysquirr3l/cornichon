---
title: "Toolkit · Overview"
description: "The parts around the menus: palettes, motion, widgets, text, and transitions."
sidebar:
  group: Toolkit
  order: 1
---

cornichon started as a set of menus. The toolkit is everything around them:
the parts that make a whole terminal interface feel designed rather than
assembled.

| Area | What you get |
| --- | --- |
| [Palettes & colour](./palettes) | Six complete palettes, gradients, per-person colours, 256-colour fallback |
| [Motion](./motion) | Motion levels, density, easing — animation as a pure function of time |
| [Widgets](./widgets) | `Pane`, `Splash`, `ToastView`, `KeySheet`, `Bubble`, and painting primitives |
| [Text](./text) | Rich text from HTML, a multi-line `TextEditor`, `:shortcode:` emoji |
| [Transitions](./transitions) | tachyonfx presets behind the `fx` feature |

Run the showcase to see all of it at once:

```bash
cargo run -p cornichon-showcase
```

## How the pieces fit

The toolkit follows the same layering as the menus:

- **`domain`** holds values: `Palette`, `Motion`, `Density`, `Wordmark`, rich
  text, colour arithmetic. No terminal, no clock.
- **`application`** holds state machines: `TextEditor` (whose `update` is
  total, like a menu's) and `ToastStack` (which is told the time rather than
  reading it).
- **`adapters::ratatui`** draws: widgets and painting functions that take a
  palette and, when they animate, a time `t` in seconds.

## A frame, in order

Most interfaces built on the toolkit draw each frame the same way:

1. Fill the background with `palette.bg`.
2. Draw panes with [`Pane`](./widgets#pane), and their contents.
3. Run [`flow_border`](./widgets#the-flowing-border) over the focused pane.
4. Draw toasts with [`ToastView`](./widgets#toasts).
5. For a modal, [`dim_area`](./widgets#painting) the screen, then draw it.
6. Start any [transitions](./transitions) and process them.
7. Finally [`quantize`](./palettes#terminals-without-24-bit-colour) for
   terminals without 24-bit colour.

The order matters: the flowing border must run before anything is drawn over
it, and quantizing must come last so every colour is mapped.

## Built with it

[boomslang](https://github.com/greysquirr3l/boomslang), a terminal client for
Microsoft Teams, is the toolkit's first full application, and the place most
of it was first built.
