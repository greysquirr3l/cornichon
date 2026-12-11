#!/usr/bin/env python3
"""Check that the site changelog and the repository changelog are the same.

The changelog exists twice: as `CHANGELOG.md` at the repository root, which
is what GitHub and crates.io show, and as a page under
`site/src/content/docs/appendices/`, which is what the site renders. They
have to be edited in both places, and editing one without the other leaves a
silently wrong documentation page.

Three differences are expected and are normalized away:

  * the site page carries YAML frontmatter, the root file does not
  * the root file opens with a "Changelog" heading; the site renders its
    `title` instead
  * internal links are extensionless on the site (`./roadmap`) and
    file-style in the root file (`./roadmap.md`)

Run from the repository root:

    python3 site/scripts/check-changelog.py

Exits 0 when they match, 1 when they do not.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
ROOT_CHANGELOG = REPO / "CHANGELOG.md"
SITE_CHANGELOG = REPO / "site" / "src" / "content" / "docs" / "appendices" / "changelog.md"

FRONTMATTER_RE = re.compile(r"\A---\n.*?\n---\n\s*", re.DOTALL)
LINK_RE = re.compile(r"\]\((\.{1,2}/)?([A-Za-z0-9_\-/]+)\.md(#[^)]*)?\)")


def normalize(text: str) -> str:
    """Reduce a changelog to the text the two copies are expected to share."""
    text = FRONTMATTER_RE.sub("", text, count=1)
    text = re.sub(r"\A# Changelog\n+", "", text, count=1)
    text = LINK_RE.sub(lambda m: f"]({m.group(1) or ''}{m.group(2)}{m.group(3) or ''})", text)
    return text.rstrip() + "\n"


def main() -> int:
    for path in (ROOT_CHANGELOG, SITE_CHANGELOG):
        if not path.is_file():
            print(f"error: {path} not found", file=sys.stderr)
            return 1

    root = normalize(ROOT_CHANGELOG.read_text(encoding="utf-8"))
    site = normalize(SITE_CHANGELOG.read_text(encoding="utf-8"))

    if root == site:
        print("changelog: the root file and the site page match")
        return 0

    print("error: the changelog copies have drifted apart.", file=sys.stderr)
    print("  CHANGELOG.md", file=sys.stderr)
    print("  site/src/content/docs/appendices/changelog.md", file=sys.stderr)
    print("Edit both, or copy one over the other.", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
