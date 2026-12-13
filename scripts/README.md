# Git hooks

The hooks here are tracked in the repository and installed per machine.
They are **OS-agnostic**: the same file runs on macOS and on Linux, so
there is no per-OS copy to keep in step.

| Hook | What it does |
| ---- | ------------ |
| `commit-msg` | Refuses a subject that is not a Conventional Commit, and a message carrying an agent/tool attribution trailer. |
| `pre-push` | Runs the checks CI runs — fmt, clippy, tests, doctests, `cargo deny` — and blocks the push when one fails. |

## Install

```bash
./scripts/install-hooks.sh              # into the repository in the current directory
./scripts/install-hooks.sh /path/to/repo
./scripts/install-hooks.sh --uninstall  # remove them again
```

The installer writes into `.git/hooks/`, which git does not track. An
existing hook is backed up to `<hook>.bak` first; `--uninstall` puts the
backup back.

## A machine-local copy

A hook that has to differ on one machine lives beside the tracked one as
`scripts/<hook>.local`. It is git-ignored, and the installer prefers it
when it is there. The tracked hook stays the one everybody else runs.

## Hooks this repository does not track

`post-commit` and `post-merge` belong to the tools that install them —
`coraline` and `tralfamadore`. They are not tracked here, because two
owners for one file is how a hook ends up half-updated. Both tools write
hooks that resolve their binary at run time, so the copy that runs is
portable on macOS and on Linux alike.