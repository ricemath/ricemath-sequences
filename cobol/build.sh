#!/usr/bin/env bash
# Build and run the COBOL tests and the example. Usage: cobol/build.sh [static|shared]
# Needs cobc (GnuCOBOL 3 or later) and the C library built in target/release.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
mode="${1:-static}"
out=target/cobol
mkdir -p "$out"
command -v cobc >/dev/null 2>&1 || { echo "cobol/build.sh: cobc is not installed" >&2; exit 1; }
case "$mode" in
  static) link=(target/release/libricemath_sequences_capi.a -ldl -lpthread -lm) ;;
  shared) link=(-L target/release -lricemath_sequences_capi -Wl,-rpath,"$PWD/target/release") ;;
  *) echo "usage: cobol/build.sh [static|shared]" >&2; exit 2 ;;
esac
for prog in tests/test_fixtures tests/test_arrays examples/example; do
  name="$out/${prog##*/}-$mode"
  cobc -x -free -Wall -I cobol/copy "cobol/$prog.cob" "${link[@]/#-Wl*/-Wl,-rpath,$PWD/target/release}" -o "$name"
done
"$out/test_fixtures-$mode" tests/fixtures/values.tsv
"$out/test_arrays-$mode"
"$out/example-$mode"
