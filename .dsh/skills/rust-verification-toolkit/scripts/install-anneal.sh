#!/usr/bin/env bash
# Install cargo-anneal, vendor its bundled agent skills, and wire up a Linux
# verification harness.
#
#   scripts/install-anneal.sh [--root DIR] [--version VER]
#
# Produces, under the target root:
#   tools/anneal/skills/*.SKILL.md     vendored agent skills (cargo-anneal,
#                                      spec-authoring, proof-scaling, boundary-audit)
#   tools/anneal/linux/{Dockerfile,run.sh}
#
# Hard platform fact: `cargo anneal verify` (and `setup`, which fetches the
# pinned omnibus archive) requires x86-64 Linux with glibc. On macOS it fails
# closed with "the downloadable alpha toolchain requires x86-64 Linux with
# glibc". Everything else — init, skill, inspect, shard-plan — is portable.
set -euo pipefail

CARGO_ANNEAL_VERSION="${CARGO_ANNEAL_VERSION:-0.2.0-alpha.18}"
skill_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
root=""

while (( $# )); do
  case "$1" in
    --root) root="${2:?}"; shift 2 ;;
    --version) CARGO_ANNEAL_VERSION="$2"; shift 2 ;;
    -h|--help) sed -n '2,18p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done
if [[ -z "$root" ]]; then
  root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
fi
root="$(cd "$root" && pwd)"

if cargo-anneal --version 2>/dev/null | grep -q "$CARGO_ANNEAL_VERSION"; then
  echo "→ cargo-anneal $CARGO_ANNEAL_VERSION already installed"
else
  echo "→ installing cargo-anneal@$CARGO_ANNEAL_VERSION (takes a few minutes)"
  cargo install --locked cargo-anneal --version "$CARGO_ANNEAL_VERSION" --force
fi

mkdir -p "$root/tools/anneal/skills"
for topic in cargo-anneal spec-authoring proof-scaling boundary-audit; do
  cargo anneal skill "$topic" > "$root/tools/anneal/skills/$topic.SKILL.md"
  printf '  vendored skill: %-15s %s lines\n' "$topic" "$(wc -l < "$root/tools/anneal/skills/$topic.SKILL.md" | tr -d ' ')"
done

mkdir -p "$root/tools/anneal/linux"
cp "$skill_dir/assets/anneal-linux/Dockerfile" "$root/tools/anneal/linux/Dockerfile"
cp "$skill_dir/assets/anneal-linux/run.sh" "$root/tools/anneal/linux/run.sh"
chmod +x "$root/tools/anneal/linux/run.sh"
echo "  wired Linux harness: tools/anneal/linux/"

cargo anneal --version
echo "✓ cargo-anneal ready"
if [[ "$(uname -s)/$(uname -m)" != "Linux/x86_64" ]]; then
  echo "! this host cannot run 'cargo anneal verify' — use tools/anneal/linux/run.sh"
fi
