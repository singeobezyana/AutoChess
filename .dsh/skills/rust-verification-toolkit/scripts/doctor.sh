#!/usr/bin/env bash
# Health check for the Rust verification toolkit in a project root.
#
#   scripts/doctor.sh [--root DIR]
#
# Exit 0 = everything this OS can run is healthy
# Exit 2 = a required piece is missing or broken
# Exit 3 = healthy but a capability is unavailable here (e.g. Anneal needs Linux)
set -uo pipefail

root=""
while (( $# )); do
  case "$1" in
    --root) root="${2:?}"; shift 2 ;;
    -h|--help) sed -n '2,9p' "$0"; exit 0 ;;
    *) root="$1"; shift ;;
  esac
done
if [[ -z "$root" ]]; then
  root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
fi
root="$(cd "$root" && pwd)"

fail=0
degraded=0
ok()   { printf '  \033[32mok\033[0m      %s\n' "$1"; }
warn() { printf '  \033[33mwarn\033[0m    %s\n' "$1"; degraded=1; }
bad()  { printf '  \033[31mfail\033[0m    %s\n' "$1"; fail=1; }
info() { printf '  \033[2minfo\033[0m    %s\n' "$1"; }

echo "rust-verification toolkit — doctor"
echo "project:  $root"
echo "platform: $(uname -s) $(uname -m)"
echo

echo "[toolchain]"
for t in rustc cargo rustup; do
  if command -v "$t" >/dev/null 2>&1; then
    ok "$t $("$t" --version 2>/dev/null | head -1 | cut -c1-60)"
  else
    bad "$t not found on PATH"
  fi
done

echo "[verus]"
if [[ -x "$root/tools/verus/verus" ]]; then
  tmp="$(mktemp -d)"
  cat > "$tmp/smoke.rs" <<'RS'
use vstd::prelude::*;
verus! {
proof fn smoke(x: u32)
    ensures x == x,
{
}
}
RS
  if out=$("$root/bin/verus" --crate-type=lib "$tmp/smoke.rs" 2>&1); then
    ok "verus $("$root/tools/verus/verus" --version 2>/dev/null | head -1) — $(echo "$out" | tail -1)"
  else
    bad "verus smoke proof failed: $(echo "$out" | tail -3 | tr '\n' ' ')"
    if echo "$out" | grep -q "toolchain"; then
      info "fix: rustup toolchain install $(sed -n 's/.*"toolchain": "\([^ "]*\).*/\1/p' "$root/tools/verus/version.json")"
    fi
  fi
  rm -rf "$tmp"
  [[ -x "$root/bin/cargo-verus" ]] && ok "bin/cargo-verus present (cargo verus ...)" \
    || warn "bin/cargo-verus missing — 'cargo verus' unavailable"
else
  bad "tools/verus missing"
  info "fix: scripts/install-verus.sh --root $root"
fi

echo "[anneal]"
if command -v cargo-anneal >/dev/null 2>&1; then
  ok "cargo-anneal $(cargo-anneal --version 2>/dev/null | head -1)"
  if [[ "$(uname -s)/$(uname -m)" == "Linux/x86_64" ]]; then
    ok "platform supports 'cargo anneal verify'"
  else
    warn "'cargo anneal verify' needs x86-64 Linux + glibc; this host is $(uname -s)/$(uname -m)"
    info "portable here: init, skill, inspect — verify via tools/anneal/linux/run.sh"
  fi
  [[ -d "$root/tools/anneal/skills" ]] \
    && ok "vendored skills: $(find "$root/tools/anneal/skills" -name '*.SKILL.md' | wc -l | tr -d ' ')" \
    || warn "anneal skills not vendored"
else
  bad "cargo-anneal not found"
  info "fix: scripts/install-anneal.sh --root $root"
fi

echo "[ohmyrust]"
if command -v ohmyrust >/dev/null 2>&1; then
  ok "ohmyrust $(ohmyrust --version 2>/dev/null | head -1)"
  if out=$(ohmyrust doctor --cwd "$root" 2>&1); then
    ok "ohmyrust doctor: $(echo "$out" | head -1 | cut -c1-70)"
  else
    warn "ohmyrust doctor reported a blocking issue"
    info "run 'ohmyrust doctor --cwd $(pwd)' for the full report"
  fi
else
  bad "ohmyrust not found"
  info "fix: scripts/install-ohmyrust.sh --root $root"
fi

echo "[skills]"
[[ -f "$root/.dsh/skills/rust-verification-toolkit/SKILL.md" ]] \
  && ok "project skill: .dsh/skills/rust-verification-toolkit" \
  || warn "project skill not found under .dsh/skills/"
[[ -f "$root/.agents/skills/ohmyrust/SKILL.md" ]] \
  && ok "ohmyrust agent skill: .agents/skills/ohmyrust" \
  || warn "ohmyrust agent skill not installed"

echo
if (( fail )); then
  echo "result: FAIL"; exit 2
elif (( degraded )); then
  echo "result: DEGRADED (usable, with the limitations above)"; exit 3
else
  echo "result: OK"; exit 0
fi
