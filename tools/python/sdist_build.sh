#!/usr/bin/env bash
# Compatibility entry point for the Python source package builder.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
exec bash "$root/tools/python/build_sdist.sh" "$@"
