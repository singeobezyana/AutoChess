#!/usr/bin/env bash
# Run Anneal verification inside a Linux x86-64 container.
#
#   tools/anneal/linux/run.sh                       # verify the bundled example
#   tools/anneal/linux/run.sh verify --request path/to/request.json
#   tools/anneal/linux/run.sh inspect receipt.json
#
# Needs a container runtime that can run linux/amd64. On Apple Silicon install
# one first:
#   brew install colima docker && colima start --vm-type vz --cpu 4 --memory 8
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
version="${CARGO_ANNEAL_VERSION:-0.2.0-alpha.18}"
image="anneal-linux:${version}"

engine="${CONTAINER_ENGINE:-}"
if [[ -z "$engine" ]]; then
  for candidate in docker podman; do
    if command -v "$candidate" >/dev/null 2>&1; then engine="$candidate"; break; fi
  done
fi
if [[ -z "$engine" ]]; then
  cat >&2 <<'MSG'
No container runtime found (docker or podman).

Anneal verification needs x86-64 Linux + glibc, so it cannot run natively on
macOS. Pick one of:

  # local Linux VM / container runtime (recommended on macOS)
  brew install colima docker
  colima start --vm-type vz --cpu 4 --memory 8

  # or run the same command on any Linux x86-64 host with Rust installed
  cargo install --locked cargo-anneal --version 0.2.0-alpha.18 && cargo anneal setup

  # or use .github/workflows/verify.yml, which runs it on ubuntu-24.04
MSG
  exit 2
fi

if ! "$engine" image inspect "$image" >/dev/null 2>&1; then
  echo "→ building $image (first run only; downloads the pinned toolchain)"
  "$engine" build --platform linux/amd64 -t "$image" "$root/tools/anneal/linux"
fi

if (( $# )); then
  exec "$engine" run --rm --platform linux/amd64 -v "$root:/work" -w /work "$image" "$@"
fi

exec "$engine" run --rm --platform linux/amd64 -v "$root:/work" -w /work "$image" \
  verify --request tools/examples/anneal/scalar/request.json \
  --receipt-out tools/examples/anneal/scalar/receipt.json
