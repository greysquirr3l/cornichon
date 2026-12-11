#!/usr/bin/env python3
"""One-shot migration: mdBook `book/src/**` -> Starlight `src/content/docs/**`.

Run once from the repo root:

    python3 site/scripts/migrate-book.py

The mdBook source is the input; this script rewrites it into Starlight's
content-collection layout:

  * adds YAML frontmatter (`title`, `description`, sidebar `group`/`order`)
  * drops the leading `# Heading` (Starlight renders `title` as the H1)
  * converts mdBook code-fence attributes to plain Shiki languages
  * rewrites internal `](./x.md)` links to Starlight's extensionless URLs

The script is a migration artifact, not a permanent build step: the mdBook
tree is deleted in the same commit that adds the Starlight tree.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
BOOK_SRC = REPO / "book" / "src"
DOCS = REPO / "site" / "src" / "content" / "docs"

# mdBook page -> (Starlight relative path, sidebar group, order, description)
#
# The `SUMMARY.md` sections map onto Starlight sidebar groups. mdBook's nested
# sub-entries (`./x.md#anchor`) are heading anchors within a page; Starlight
# generates those automatically, so no separate files are created for them.
PAGES: list[tuple[str, str, str, int, str]] = [
    (
        "introduction.md",
        "getting-started/introduction.md",
        "Getting started",
        1,
        "What cornichon is, the design philosophy behind it, and where the "
        "visual designs come from.",
    ),
    (
        "install.md",
        "getting-started/install.md",
        "Getting started",
        2,
        "Add cornichon to your Cargo.toml and pick a theme.",
    ),
    (
        "quickstart.md",
        "getting-started/quickstart.md",
        "Getting started",
        3,
        "A working SlashMenu in ~50 lines of ratatui wiring, end-to-end.",
    ),
    (
        "widgets/slash-menu.md",
        "widgets/slash-menu.md",
        "Widgets",
        1,
        "A filterable /command palette, modelled on Claude Code's "
        "slash-command UI.",
    ),
    (
        "widgets/select-menu.md",
        "widgets/select-menu.md",
        "Widgets",
        2,
        "A single-select list with hotkeys and substring filtering.",
    ),
    (
        "widgets/permission-prompt.md",
        "widgets/permission-prompt.md",
        "Widgets",
        3,
        "The three-option permission chooser, with 1/2/3 hotkeys attached.",
    ),
    (
        "widgets/project-picker.md",
        "widgets/project-picker.md",
        "Widgets",
        4,
        "A project-directory chooser with a trailing custom option.",
    ),
    (
        "widgets/shortcuts-modal.md",
        "widgets/shortcuts-modal.md",
        "Widgets",
        5,
        "A categorized, expandable keyboard-shortcuts modal.",
    ),
    (
        "spinners/overview.md",
        "spinners/overview.md",
        "Spinners",
        1,
        "Cadence, tick, and the total-animation semantics behind them.",
    ),
    (
        "spinners/styles.md",
        "spinners/styles.md",
        "Spinners",
        2,
        "61 deterministic animation styles across nine families.",
    ),
    (
        "spinners/animation.md",
        "spinners/animation.md",
        "Spinners",
        3,
        "Driving the spinner: advance() vs tick_at(), and clock sources.",
    ),
    (
        "themes.md",
        "themes.md",
        "Reference",
        1,
        "The built-in CLAUDE, CODEX, and GROK themes, and custom themes.",
    ),
    (
        "architecture.md",
        "architecture.md",
        "Reference",
        2,
        "The layered layout, the pragmatic ratatui stance, and the "
        "conventions the crate holds itself to.",
    ),
    (
        "testing.md",
        "testing.md",
        "Reference",
        3,
        "State-machine unit tests, buffer render tests, and the lint "
        "profile.",
    ),
    (
        "contributing/cookbook.md",
        "contributing/cookbook.md",
        "Contributing",
        1,
        "A widget cookbook: build a menu widget from scratch.",
    ),
    (
        "contributing/stateful.md",
        "contributing/stateful.md",
        "Contributing",
        2,
        "Why the crate does not implement StatefulWidget.",
    ),
    (
        "appendices/roadmap.md",
        "appendices/roadmap.md",
        "Appendices",
        1,
        "The 15 milestones closed in the 0.1.0 release, grouped by area.",
    ),
    (
        "appendices/changelog.md",
        "appendices/changelog.md",
        "Appendices",
        2,
        "Release notes for cornichon.",
    ),
]

DOCS_REL: dict[str, str] = {src: dest for src, dest, *_ in PAGES}

# mdBook code-fence attributes -> Shiki language.
#
#   ```rust,no_run  -> ```rust
#   ```rust,ignore  -> ```rust
#
# Shiki has no `no_run` / `ignore` concept; those are rustdoc directives that
# only mean something to `cargo test --doc`. The site does not run the
# examples, so the attribute is dropped and the fence keeps its language.
FENCE_RE = re.compile(r"^```(rust|toml|bash|text|md|json)(,(no_run|ignore|should_panic))?$")

# Internal markdown link. Starlight serves content at extensionless URLs.
LINK_RE = re.compile(r"\]\((\.{1,2}/)?([A-Za-z0-9_\-/]+)\.md(#[^)]*)?\)")


def to_frontmatter(title: str, description: str, group: str, order: int) -> str:
    return (
        "---\n"
        f'title: "{title}"\n'
        f'description: "{description}"\n'
        "sidebar:\n"
        f"  group: {group}\n"
        f"  order: {order}\n"
        "---\n\n"
    )


def strip_title(body: str) -> tuple[str, str]:
    """Remove the leading `# Heading`; return (title, remaining body)."""
    lines = body.split("\n")
    for idx, line in enumerate(lines):
        if line.startswith("# "):
            return line[2:].strip(), "\n".join(lines[idx + 1 :]).lstrip("\n")
    return "", body


def convert_fences(body: str) -> str:
    out = []
    in_fence = False
    for line in body.split("\n"):
        if not in_fence and line.startswith("```"):
            m = FENCE_RE.match(line)
            if m:
                out.append(f"```{m.group(1)}")
                in_fence = True
                continue
        if in_fence and line.strip() == "```":
            out.append("```")
            in_fence = False
            continue
        out.append(line)
    return "\n".join(out)


def relpath(target: str, start: str) -> str:
    """os.path.relpath over posix-style strings, without importing os."""
    t = [p for p in target.split("/") if p and p != "."]
    s = [p for p in start.split("/") if p and p != "."]
    common = 0
    while common < len(t) and common < len(s) and t[common] == s[common]:
        common += 1
    up = [".."] * (len(s) - common)
    return "/".join(up + t[common:])


def rewrite_links(body: str, source_rel: str) -> str:
    """Rewrite `./x.md` links to extensionless Starlight URLs.

    The target is resolved relative to the source page's directory, then
    expressed relative to the page's new location. Starlight routes are
    directory-based: `getting-started/install` serves `getting-started/install.md`.
    """
    src_dir = Path(source_rel).parent.as_posix()
    dest_dir = Path(DOCS_REL[source_rel]).parent.as_posix()

    def repl(m: re.Match[str]) -> str:
        target, anchor = m.group(2), m.group(3) or ""
        resolved = f"{src_dir}/{target}" if src_dir else target
        resolved = re.sub(r"^/", "", resolved)
        rel = relpath(resolved, dest_dir)
        if not rel.startswith("."):
            rel = f"./{rel}"
        return f"]({rel}{anchor})"

    return LINK_RE.sub(repl, body)


def main() -> int:
    if not BOOK_SRC.is_dir():
        print(f"error: {BOOK_SRC} not found", file=sys.stderr)
        return 1

    for src, dest, group, order, description in PAGES:
        src_path = BOOK_SRC / src
        if not src_path.is_file():
            print(f"error: missing {src_path}", file=sys.stderr)
            return 1

        raw = src_path.read_text(encoding="utf-8")
        title, body = strip_title(raw)
        if not title:
            title = dest.rsplit("/", 1)[-1].removesuffix(".md").replace("-", " ").title()

        body = convert_fences(body)
        body = rewrite_links(body, src)

        dest_path = DOCS / dest
        dest_path.parent.mkdir(parents=True, exist_ok=True)
        dest_path.write_text(
            to_frontmatter(title, description, group, order) + body,
            encoding="utf-8",
        )
        print(f"  {src} -> {dest}")

    print(f"\nwrote {len(PAGES)} pages to {DOCS}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
