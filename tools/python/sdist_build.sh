#!/usr/bin/env bash
# Usage: tools/python/sdist_build.sh <output folder>
# Builds the Python source package into the folder, with maturin run in python/.
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 <output folder>" >&2; exit 2; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
mkdir -p "$1"
out="$(cd "$1" && pwd)"
cmp "$root/LICENSE-MIT" "$root/python/LICENSE-MIT"
cmp "$root/LICENSE-APACHE" "$root/python/LICENSE-APACHE"
cd "$root/python"
if python3 -c 'import maturin' >/dev/null 2>&1; then
  python3 -m maturin sdist --out "$out"
else
  maturin sdist --out "$out"
fi
