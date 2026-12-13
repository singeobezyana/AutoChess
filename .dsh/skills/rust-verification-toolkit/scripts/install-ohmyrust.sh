#!/usr/bin/env bash
# Install the ohmyrust CLI and drop its agent-skill bundle into a project.
#
#   scripts/install-ohmyrust.sh [--root DIR]
#
# Installs the binary via `cargo install` (source checkout in vendor/ohmyrust is
# used when present) and writes the skill bundle to <root>/.agents/skills/ohmyrust.
set -euo pipefail

root=""
while (( $# )); do
  case "$1" in
    --root) root="${2:?}"; shift 2 ;;
    -h|--help) sed -n '2,10p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done
if [[ -z "$root" ]]; then
  root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
fi
root="$(cd "$root" && pwd)"

if [[ -d "$root/vendor/ohmyrust" ]]; then
  echo "→ installing from vendored source (vendor/ohmyrust)"
  cargo install --path "$root/vendor/ohmyrust" --locked --force
else
  echo "→ installing from crates.io"
  cargo install --locked ohmyrust --force
fi

ohmyrust --version
echo "→ installing skill bundle into .agents/skills/ohmyrust"
ohmyrust install --project "$root"
echo "✓ ohmyrust ready — try: ohmyrust doctor $root"
