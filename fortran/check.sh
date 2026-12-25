#!/usr/bin/env bash
# Builds and tests the Fortran binding against the shared C library (capi/).
# Run after: cargo build --release -p ricemath-sequences-capi
# A missing tool or library is an error, never a skip.
# -Wno-c-binding-type: gfortran does not know that a 16-byte integer (u128/i128) is C interoperable.
# -Wl,--no-as-needed: fpm puts the link flags before its objects, so the library must stay linked.
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
root="$(cd "${BASH_SOURCE[0]%/*}/.." && pwd)"
command -v fpm >/dev/null || { echo "fortran: fpm is missing" >&2; exit 1; }
command -v gfortran >/dev/null || { echo "fortran: gfortran is missing" >&2; exit 1; }
[[ -f "$root/target/release/libricemath_sequences_capi.so" ]] || { echo "fortran: libricemath_sequences_capi.so is missing" >&2; exit 1; }
export LIBRARY_PATH="$root/target/release" LD_LIBRARY_PATH="$root/target/release"
export RICEMATH_FIXTURES="$root/tests/fixtures"
cd "$root/fortran"
flags="-Wall -Wextra -Werror -Wno-c-binding-type -std=gnu"
link="-Wl,--no-as-needed -lricemath_sequences_capi"
fpm build --profile release --flag "$flags" --link-flag "$link"
fpm test --profile release --flag "$flags" --link-flag "$link"
mkdir -p "$root/target"
fpm run --example example --profile release --flag "$flags" --link-flag "$link" | tee "$root/target/fortran-example.txt"
