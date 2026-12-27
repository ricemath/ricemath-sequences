#!/usr/bin/env bash
# Usage: tools/python/stage_licences.sh
# Copies LICENSE-MIT, LICENSE-APACHE and NOTICE from the repository root into python/ before maturin builds a wheel.
# Stops with an error when one of the root files is missing; maturin would otherwise build a wheel without it.
set -euo pipefail
[ "$#" -eq 0 ] || { echo "usage: $0" >&2; exit 2; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$root/$name" ]; then
    echo "stage_licences: $name is missing in the repository root" >&2
    exit 1
  fi
done
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$name" "$root/python/$name"
done
echo "staged LICENSE-MIT, LICENSE-APACHE and NOTICE into python/"
