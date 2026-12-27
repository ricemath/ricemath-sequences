#!/usr/bin/env bash
# Usage: tools/python/build_sdist.sh <output folder>
# Builds the Python source package from python/ and restores temporary licence copies.
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 <output folder>" >&2; exit 2; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
mkdir -p "$1"
out="$(cd "$1" && pwd)"
cd "$root/python"
tmp="$(mktemp -d "$root/python/.sdist-licenses.XXXXXX")"
restore_licenses() {
  for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
    if [ -f "$tmp/$name" ]; then
      mv "$tmp/$name" "$root/python/$name"
    fi
  done
  rmdir "$tmp"
}
trap restore_licenses EXIT
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -f "$name" ]; then
    mv "$name" "$tmp/$name"
  fi
done
"${MATURIN:-maturin}" sdist --out "$out"
