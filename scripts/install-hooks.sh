#!/usr/bin/env bash
# Install the tracked git hooks into a repository.
#
# Usage:
#     ./scripts/install-hooks.sh              # into the repository in the current directory
#     ./scripts/install-hooks.sh <path>       # into the repository at <path>
#     ./scripts/install-hooks.sh --uninstall  # remove the hooks this installer installed
#
# The hooks in scripts/ are OS-agnostic: the same file runs on macOS
# and on Linux, so there is no per-OS copy to keep in step. A machine
# that needs a different copy keeps it beside the tracked one as
# scripts/<hook>.local — git-ignored — and this installer prefers it
# when it is there.
#
# An existing hook is backed up to <hook>.bak before it is replaced, so
# nothing is lost; --uninstall puts the backup back.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOKS=(commit-msg pre-push)

TARGET="."
UNINSTALL=0

for argument in "$@"; do
    case "$argument" in
        --uninstall) UNINSTALL=1 ;;
        -*) echo "unknown option: $argument" >&2; exit 2 ;;
        *) TARGET="$argument" ;;
    esac
done

if ! git -C "$TARGET" rev-parse --git-dir >/dev/null 2>&1; then
    echo "not a git repository: $TARGET" >&2
    exit 1
fi

# The absolute path, not the relative one: `rev-parse --git-dir` answers
# ".git" for a repository in the current directory, which would be
# resolved against the wrong place once the installer moves on.
GIT_DIR="$(git -C "$TARGET" rev-parse --absolute-git-dir)"
HOOK_DIR="$GIT_DIR/hooks"

if [ "$UNINSTALL" -eq 1 ]; then
    for hook in "${HOOKS[@]}"; do
        if [ -e "$HOOK_DIR/$hook" ]; then
            rm "$HOOK_DIR/$hook"
            echo "  removed $hook"
        fi
        if [ -e "$HOOK_DIR/$hook.bak" ]; then
            mv "$HOOK_DIR/$hook.bak" "$HOOK_DIR/$hook"
            echo "  restored $hook from its backup"
        fi
    done
    exit 0
fi

mkdir -p "$HOOK_DIR"

echo "installing git hooks into $HOOK_DIR"

for hook in "${HOOKS[@]}"; do
    source_hook="$SCRIPT_DIR/$hook"

    if [ -f "$SCRIPT_DIR/$hook.local" ]; then
        source_hook="$SCRIPT_DIR/$hook.local"
        echo "  · $hook (machine-local copy)"
    elif [ ! -f "$source_hook" ]; then
        echo "  - $hook (no tracked hook, skipping)"
        continue
    fi

    if [ -e "$HOOK_DIR/$hook" ] && cmp -s "$source_hook" "$HOOK_DIR/$hook"; then
        echo "  = $hook (already up to date)"
        continue
    fi

    if [ -e "$HOOK_DIR/$hook" ]; then
        cp "$HOOK_DIR/$hook" "$HOOK_DIR/$hook.bak"
    fi

    cp "$source_hook" "$HOOK_DIR/$hook"
    chmod +x "$HOOK_DIR/$hook"
    echo "  ✓ $hook"
done

cat <<'EOF'

commit-msg (runs before the commit is written):
  • refuses a subject that is not a Conventional Commit
  • refuses a message carrying an agent/tool attribution trailer

pre-push (runs before each push):
  • runs the checks CI runs: fmt, clippy, tests, doctests, cargo-deny

To bypass: git commit --no-verify / git push --no-verify
EOF