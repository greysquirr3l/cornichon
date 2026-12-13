---
title: "Toolkit · Widgets"
description: "Pane, Splash, ToastView, KeySheet, Bubble, and the painting primitives."
sidebar:
  group: Toolkit
  order: 4
---

## Pane

The frame round a region: rounded, filled with `palette.panel`. In focus, the
title is painted along the gradient behind a `◆`.

```rust
use cornichon::adapters::ratatui::pane::Pane;

let block = Pane::new(&palette, "Inbox").focused(true).phase(t * 0.15).block();
```

`phase` slides the title's gradient; animate it for a living title.

## The flowing border

```rust
cornichon::adapters::ratatui::paint::flow_border(buf, focused_area, &palette, t, 1.0);
```

Recolours the box-drawing cells of a pane's border so the gradient flows round
it. Titles are left alone. Run it after the pane is drawn and before anything
is drawn over it.

## Splash

An opening screen: the title set in the block font decrypts out of glyph rain,
a shimmer sweeps it, the tagline types itself out, a snake slithers
underneath, and a status line says what is happening.

```rust
use cornichon::adapters::ratatui::splash::Splash;

frame.render_widget(
    &Splash::new("myapp", &palette)
        .tagline("does a thing, beautifully")
        .status("loading")
        .time(opened.elapsed().as_secs_f32())
        .motion(motion),
    area,
);
```

Narrow terminals get a one-line wordmark instead. `Wordmark::new(text)` is the
font on its own — A–Z, 0–9, `-`, `.`, `!` — if you want the letters somewhere
else.

## Toasts

`ToastStack` holds notifications and ages them; `ToastView` draws them in the
top right of an area, newest on top, sliding in and fading out.

```rust
use cornichon::{ToastKind, ToastStack};
use cornichon::adapters::ratatui::toast::ToastView;

toasts.push(ToastKind::Success, "Saved", "3 files", Instant::now());
// each frame:
toasts.prune(now);
frame.render_widget(ToastView::new(&toasts, &palette, now).motion(motion), area);
```

Errors stay up for seven seconds, messages six, everything else three and a
half. The stack keeps four by default.

## KeySheet

Every key on one sheet, in two balanced columns of keycaps. It takes the same
`ShortcutsGroup`s as `ShortcutsModal`.

```rust
let sheet = KeySheet::new(&groups, &palette).title("keys").footer(footer_line);
let rect = centered(area, 80, sheet.height());
frame.render_widget(&sheet, rect);
```

## Bubble

A chat bubble: rows of content on a tinted fill, on the left or right of a
pane. Cozy bubbles get rounded caps drawn in quadrant blocks.

```rust
use cornichon::adapters::ratatui::bubble::{Bubble, BubbleRow, Side};

let width = Bubble::content_width(pane_width, 6); // wrap content to this
let lines = Bubble::new(Side::Left, pane_width, fill)
    .inset(6) // room for an avatar
    .density(density)
    .rows(rows)
    .lines();
```

Each `BubbleRow` carries its own background, so a single message in a bubble
can glow or be highlighted.

## Painting

`paint` holds the small pieces:

| Function | Draws |
| --- | --- |
| `gradient_text` | text along the gradient, optionally with a moving shimmer |
| `avatar` | `▐AB▌` — initials on a coloured disc |
| `keycap` | a key on a raised chip and what it does |
| `mode_pill` | ` MODE ` trailing off through `▓▒░` |
| `skeleton_bar` | a loading placeholder with a shimmer |
| `spinner` | a spinner frame for time `t` |
| `dim_area` | the backdrop behind a modal |
| `quantize` | colours fitted to the terminal |
