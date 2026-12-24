#!/usr/bin/env bash
# Builds and tests the Fortran binding against the static C library (capi/).
# Run after: cargo build --release -p ricemath-sequences-capi
# -Wno-c-binding-type: gfortran does not know that a 16-byte integer (u128/i128) is C interoperable.
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
root="$(cd "${BASH_SOURCE[0]%/*}/.." && pwd)"
lib="$root/target/release/libricemath_sequences_capi.a"
[[ -f "$lib" ]] || { echo "fortran: $lib is missing" >&2; exit 1; }
cd "$root/fortran"
link="$lib -ldl -lpthread -lm"
fpm build --flag "-Wall -Wextra -Werror -Wno-c-binding-type -std=gnu" --link-flag "$link"
fpm test --flag "-Wall -Wextra -Werror -Wno-c-binding-type -std=gnu" --link-flag "$link"
fpm run --example example --flag "-Wall -Wextra -Werror -Wno-c-binding-type -std=gnu" --link-flag "$link" | tee "$root/target/fortran-example.txt"
