#!/usr/bin/env bash
# Install a pinned Verus release plus the rustc toolchain it demands.
#
#   scripts/install-verus.sh [--root DIR] [--version VER]
#
# Produces, under the target root:
#   tools/verus/      the upstream release (verus, rust_verify, z3, vstd rlibs)
#   bin/verus         launcher
#   bin/cargo-verus   launcher that enables `cargo verus ...`
#
# Why the toolchain dance: the `verus` frontend hard-requires the exact rustup
# toolchain recorded in version.json (e.g. 1.100.1-aarch64-apple-darwin) and
# refuses to run if that name is absent. `rustup toolchain link` is NOT enough:
# a linked `stable` moves under you on the next rustup update.
set -euo pipefail

VERUS_VERSION="${VERUS_VERSION:-0.2026.12.06.d8ac11a}"
root=""

while (( $# )); do
  case "$1" in
    --root) root="${2:?}"; shift 2 ;;
    --version) VERUS_VERSION="$2"; shift 2 ;;
    -h|--help) sed -n '2,14p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done
if [[ -z "$root" ]]; then
  root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
fi
root="$(cd "$root" && pwd)"
mkdir -p "$root/tools" "$root/bin"

case "$(uname -s)-$(uname -m)" in
  Darwin-arm64)  asset="arm64-macos" ;;
  Darwin-x86_64) asset="x86-macos" ;;
  Linux-x86_64)  asset="x86-linux" ;;
  Linux-aarch64) asset="arm64-linux" ;;
  *) echo "unsupported platform: $(uname -s) $(uname -m)" >&2; exit 1 ;;
esac

installed=""
[[ -f "$root/tools/verus/version.json" ]] && installed="$(python3 -c \
  "import json,sys;print(json.load(open(sys.argv[1]))['verus']['version'])" \
  "$root/tools/verus/version.json" 2>/dev/null || true)"

if [[ "$installed" == "$VERUS_VERSION" ]]; then
  echo "→ tools/verus already at $VERUS_VERSION"
else
  url="https://github.com/verus-lang/verus/releases/download/release/${VERUS_VERSION}/verus-${VERUS_VERSION}-${asset}.zip"
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  echo "→ downloading $url"
  curl -fL --retry 3 --progress-bar -o "$tmp/verus.zip" "$url"
  echo "  sha256: $(shasum -a 256 "$tmp/verus.zip" | cut -d' ' -f1)"
  if [[ -n "${VERUS_SHA256:-}" ]]; then
    echo "$VERUS_SHA256  $tmp/verus.zip" | shasum -a 256 -c - >/dev/null
    echo "  sha256 verified against VERUS_SHA256"
  fi
  unzip -q -o "$tmp/verus.zip" -d "$tmp"
  rm -rf "$root/tools/verus"
  mv "$tmp/verus-${asset}" "$root/tools/verus"
fi

chmod +x "$root/tools/verus/verus" "$root/tools/verus/rust_verify" \
         "$root/tools/verus/cargo-verus" "$root/tools/verus/z3"

cat > "$root/bin/verus" <<'EOF'
#!/usr/bin/env bash
# Launcher for the project-pinned Verus release in tools/verus.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exec "$root/tools/verus/verus" "$@"
EOF
cat > "$root/bin/cargo-verus" <<'EOF'
#!/usr/bin/env bash
# Exposes the project-pinned Verus cargo integration as `cargo verus ...`
# (requires this bin/ directory to be on PATH).
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exec "$root/tools/verus/cargo-verus" "$@"
EOF
chmod 755 "$root/bin/verus" "$root/bin/cargo-verus"

toolchain="$(python3 -c "import json,sys;print(json.load(open(sys.argv[1]))['verus']['toolchain'].split(' ')[0])" \
  "$root/tools/verus/version.json")"
echo "→ pinned rust toolchain: $toolchain"
if rustup toolchain list | grep -q "^${toolchain}"; then
  echo "  already installed"
else
  rustup toolchain install "$toolchain" --profile minimal --no-self-update
fi

"$root/bin/verus" --version
echo "✓ verus ready — verify a file with: $root/bin/verus --crate-type=lib <file>.rs"
