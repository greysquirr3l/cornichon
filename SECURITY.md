# Security Policy

## Supported versions

cornichon is pre-1.0. Security fixes land on the latest minor release only.

| Version | Supported |
| ------- | --------- |
| 0.2.x   | ✅        |
| 0.1.x   | ❌        |

## Reporting a vulnerability

Please do **not** open a public issue for a security problem.

Report it privately through GitHub's
[security advisory form](https://github.com/greysquirr3l/cornichon/security/advisories/new).
Include the affected version, a minimal reproduction, and the impact you
expect.

You should get an acknowledgement within a week. Once a fix is ready, it
ships as a patch release, the advisory is published, and the fix is noted
under **Security** in the [changelog](CHANGELOG.md).

## Security posture

cornichon is a widget library. It draws into a ratatui `Buffer` and turns
key events into actions. It never touches the terminal itself.

- **No `unsafe` code.** The crate is built with `#![deny(unsafe_code)]`.
- **No I/O.** No filesystem, network or process access. The only thing it
  reads from the environment is the set of terminal-detection variables:
  `COLORTERM`, `TERM_PROGRAM`, `KITTY_WINDOW_ID`, `ALACRITTY_SOCKET` and
  `NO_COLOR` (`ports::env`).
- **No panicking paths.** No `.unwrap()`, `.expect()` or `panic!`, and
  indexing is checked (`clippy::indexing_slicing`). `update()` is total.
- **Small dependency tree.** `ratatui`, `crossterm`, `thiserror` and
  `unicode-width`. `tachyonfx` is optional and only pulled in by the `fx`
  feature.

## Untrusted text

Rendering text from other people (chat messages, issue bodies, mail) needs
care in any terminal program:

- `domain::rich::parse` and `decode_entities` decode numeric HTML entities
  such as `&#27;`. That means untrusted input can put **control
  characters, including ESC,** into `Seg::text`.
- The ratatui adapters are safe: ratatui drops control characters when it
  writes strings to a `Buffer`, so escape sequences never reach the
  terminal through cornichon's widgets.
- If you take `domain::rich` output and print it some other way (straight
  to stdout, a log or a file), strip control characters first, for
  example with `text.chars().filter(|c| !c.is_control())`.
- Link targets (`Seg::href`) are returned as-is and are never opened by
  cornichon. Validate the scheme before you open one.

The parser is a small tag scanner, not a full HTML engine. It runs no
scripts, fetches nothing, and treats `<img>` as its alt text.
