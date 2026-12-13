---
title: "Toolkit · Motion"
description: "Animation as a pure function of time: motion levels, density, and easing."
sidebar:
  group: Toolkit
  order: 3
---

## Animation is a function of time

Every animated piece of the toolkit takes a time `t` in seconds and draws the
same thing for the same `t`. Nothing keeps hidden animation state, so:

- a frame can be redrawn at any moment;
- tests can render any instant exactly;
- pausing is just not advancing `t`.

Keep one `Instant` when the app starts and pass `clock.elapsed().as_secs_f32()`.

## Motion levels

`Motion` is the user's say in how much moves:

| Level | Idle animation | Transitions |
| --- | --- | --- |
| `Full` | flowing borders, shimmer, rain, snake | yes |
| `Reduced` | none | yes |
| `Off` | none | none |

`motion.ambient()` and `motion.transitions()` answer the two questions every
widget asks. `Motion::parse` reads a setting; `next()` cycles. Offer the
setting: some people find motion distracting or worse.

## Density

`Density::Cozy` gives rounded bubbles and roomy rows; `Density::Compact` gives
flat bubbles and single-line rows. `toggle()` switches.

## Pacing frames

Idle animation needs frames; an idle screen without it does not. A good
pattern:

- Redraw on every input event.
- While something is moving — a transition, a toast, the splash — redraw
  about 30 times a second.
- While only ambient animation runs, about 15 times a second is plenty.
- Otherwise, wait for the next event.

## Easing

`ease_out_cubic`, `ease_in_out`, `glow` (a soft band around a point) and
`sweep` (where a repeating highlight band sits at time `t`) are the curves the
toolkit itself uses.
