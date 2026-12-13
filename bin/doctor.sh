#!/usr/bin/env bash
# Delegates to the canonical doctor in the project skill.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exec "$root/.dsh/skills/rust-verification-toolkit/scripts/doctor.sh" --root "$root" "$@"
