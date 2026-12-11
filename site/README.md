# cornichon documentation site

Astro + Starlight site for cornichon. Deployed to
[greysquirr3l.github.io/cornichon](https://greysquirr3l.github.io/cornichon).

This is the only published documentation surface for cornichon. It used to
mirror an mdBook tree under [`../book`](../book); the book has been retired
and the pages under `src/content/docs/**` are now the source of truth. A
change to a page is not live until the site has been deployed.

## Content

Pages live in `src/content/docs/**`, one Markdown file per route. Each one
carries its own frontmatter:

```yaml
---
title: "The toolkit"
description: "What the toolkit adds around the menus, and where each area lives."
sidebar:
  group: Toolkit
  order: 1
---
```

`title` is the H1 the page renders, and `description` is what the sidebar
and the search index show. `sidebar.group` is the section it appears under
and `sidebar.order` is its position within that section -- both are read by
the sidebar in [`astro.config.mjs`](./astro.config.mjs), which
autogenerates each group from its directory. Adding a page means adding a
file, not editing the config.

Internal links are extensionless, the way Starlight serves them:
`[the install page](../getting-started/install/)` from
`src/content/docs/widgets/`. A `.md` extension in a link will 404.

The site is deployed from a working tree, not from a commit, so nothing
upstream checks that the pages are complete. CI checks that the build
succeeds and that the built output has the expected shape -- see
[`../.github/workflows/site.yml`](../.github/workflows/site.yml).

The changelog is the one page with a second home: it is also
[`CHANGELOG.md`](../CHANGELOG.md) at the repository root, which is what GitHub
and crates.io show. The two copies have to match, so
[`scripts/check-changelog.py`](./scripts/check-changelog.py) compares them and
CI runs it:

```bash
python3 site/scripts/check-changelog.py
```

## llm.txt

`public/llm.txt` is a flat, plain-Markdown index of the site, one section per
top-level area, with a link and a one-line description for every page. It is
what LLMs and tooling read when they want the shape of the documentation
without scraping the HTML. It is hand-authored, so it needs editing by hand
when a page is added or moved.

## Develop

```bash
pnpm install
pnpm dev          # http://localhost:4321/cornichon/
```

Node 22.23.4 or newer, and pnpm 11.25.0. The pnpm version is pinned in the
`packageManager` field of `package.json`; corepack reads it, so `corepack
enable` gives you the version CI uses. Astro 7 requires node 22.23.4 at the
minimum, and that floor is what CI builds on.

## Build

```bash
pnpm build        # outputs to ./dist
pnpm preview      # serve dist locally
```

CI builds this on every PR that touches `site/` -- see
[`../.github/workflows/site.yml`](../.github/workflows/site.yml). It also runs
`astro check`, which the build does not do on its own, and it verifies the
built output has the expected shape: at least twenty pages, the `/cornichon/`
base path in the HTML, the six toolkit chapters, and `llm.txt`.

## Deploy

```bash
pnpm run deploy      # the site, to cornichon/
pnpm run deploy:dry  # stage the deploy without committing or pushing
```

Both use the deploy script in [scripts/deploy-docs.sh](./scripts/deploy-docs.sh).
It reads its config from the `deploy-docs` field of `package.json` (so the
same script works across projects), builds the artifact, rsyncs it into the
configured subdirectory of the working gh-pages clone, commits, pushes, and
then polls the live URL until it serves the content just pushed -- not merely
until it answers `200`, since a CDN still carrying the previous deploy answers
`200` immediately and would report success on a stale site.

Useful flags:

| flag                | purpose                                             |
| -----------------   | --------------------------------------------------- |
| `--rebuild`         | force a fresh build even if the build is current    |
| `--no-push`         | preview: stage but neither commit nor push, so a later real run still deploys them |
| `--skip-build`      | deploy the existing build without rebuilding        |
| `--no-poll`         | skip the live-URL check after pushing               |
| `--message MSG`     | override the auto-generated commit message          |
| `--subdir NAME`     | override the target subdir in the pages repo        |
| `--pages-repo PATH` | override the path to the gh-pages clone             |

### First-time setup

The script expects a working clone of the gh-pages repo at the path
configured in `package.json` (`../../../greysquirr3l.github.io` by default,
which resolves to `~/Projects/greysquirr3l.github.io` for a checkout at
`~/Projects/rust/cornichon`). Clone it if you haven't:

```bash
git clone git@github.com:greysquirr3l/greysquirr3l.github.io.git ~/Projects/greysquirr3l.github.io
```

The script also drops a `.nojekyll` file into the pages repo on the first
run. This is required: GitHub Pages runs Jekyll by default, and Jekyll
silently skips directories that start with `_` -- which is exactly where
Astro emits its bundled JS/CSS (the `_astro/` directory). Without
`.nojekyll` the page renders but the assets are missing.

### Pages-source conflict

GitHub Pages can only have one source per URL. A repository's own Pages site
is served at `https://greysquirr3l.github.io/<repo-name>/`, and it shadows
the user-pages repo at that path. So while `greysquirr3l/cornichon` has
Pages enabled, the site deployed at
`https://greysquirr3l.github.io/cornichon/` is not served -- even though the
files are in the repo and the build is "built".

The repository's Pages config is therefore deleted, and it must stay deleted:

```bash
gh api -X DELETE repos/greysquirr3l/cornichon/pages
```

Re-enabling it in the repo's Settings -> Pages page would take the URL back
and the site would stop being served. The deploy script detects this state on
the fourth 404 attempt and says so.
