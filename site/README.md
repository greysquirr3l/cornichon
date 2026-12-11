# cornichon documentation site

Astro + Starlight site for cornichon. Deployed to
[greysquirr3l.github.io/cornichon](https://greysquirr3l.github.io/cornichon).

The site is a **mirror of the book** under [`../book`](../book). The mdBook
tree is the source; `scripts/migrate-book.py` rewrites it into Starlight's
content-collection layout. A change to `book/src` is not live on the site
until that script has run and the site has been deployed.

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

CI builds this on every PR that touches `site/` or `book/` -- see
[`../.github/workflows/site.yml`](../.github/workflows/site.yml). It also runs
`astro check`, which the build does not do on its own, and it checks that the
committed site content still matches the book, so the site cannot silently
drift behind it.

## Sync the book

```bash
python3 site/scripts/migrate-book.py
```

Run from the repository root. It rewrites `book/src/**` into
`site/src/content/docs/**`, adds the Starlight frontmatter, drops the leading
`# Heading`, converts mdBook code-fence attributes to plain Shiki languages,
and rewrites internal `./x.md` links to extensionless URLs. A `.md` file under
`site/src/content/docs` with no entry in the script's `PAGES` map is stale and
is pruned, so renaming or deleting a book page does not leave an orphan
behind.

## Deploy

```bash
pnpm run deploy         # the site, to cornichon/
pnpm run deploy:book    # the book, to cornichon-book/
```

Both use the deploy script in [scripts/deploy-docs.sh](./scripts/deploy-docs.sh).
It reads its config from the `deploy-docs` field of `package.json` (so the
same script works across projects), builds the artifact, rsyncs it into the
configured subdirectory of the working gh-pages clone, commits, pushes, and
then polls the live URL until it serves the content just pushed -- not merely
until it answers `200`, since a CDN still carrying the previous deploy answers
`200` immediately and would report success on a stale site.

The book is a separate invocation because it is a separate artifact: mdbook
builds to `book/book/`, and the site builds to `site/dist/`. `--source-dir`
and `--build-cmd` are what let one script publish either.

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
| `--source-dir PATH` | the directory to publish (default: `dist`)          |
| `--build-cmd CMD`   | the command that produces it (default: `pnpm build`) |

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

GitHub Pages can only have one source per URL. While
`greysquirr3l/cornichon` has Pages enabled, its Pages config shadows the
user-pages repo and the site deployed at
`https://greysquirr3l.github.io/cornichon/` is not served -- even though the
files are in the repo and the build is "built".

The deploy script detects this state on the fourth 404 attempt and tells you
to run:

```bash
gh api -X DELETE repos/greysquirr3l/cornichon/pages
```

This is reversible from the repo's Settings -> Pages page. The book is
published the same way, under `cornichon-book/`, for the same reason: a
repository's own Pages site is served at `/<repo-name>/`, so it cannot also
host the user-pages subfolder of the same name.
