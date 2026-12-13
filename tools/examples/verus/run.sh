#!/usr/bin/env bash
# 验证 tools/examples/verus 下所有单文件例子（等价于 make verus）。
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
status=0
for f in "$root"/tools/examples/verus/[0-9]*.rs; do
  printf '\n\033[1m== %s\033[0m\n' "${f#"$root"/}"
  if "$root/bin/verus" --crate-type=lib "$f"; then
    :
  else
    status=1
  fi
done
exit "$status"
