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
  shared) link=(-L target/release -lricemath_sequences_capi -Q "-Wl,-rpath,$PWD/target/release") ;;
  *) echo "usage: cobol/build.sh [static|shared]" >&2; exit 2 ;;
esac
# Coverage: each function of the C header is called in a program of cobol/ or named on the page.
for fn in $(grep -o 'rm_sequences_[a-z0-9_]*(' capi/include/ricemath_sequences.h | tr -d '('); do
  grep -rqF "\"$fn\"" cobol --include=*.cob || grep -qF "$fn" cobol/README.md \
    || { echo "cobol/build.sh: $fn is not in cobol/ and not on the page" >&2; exit 1; }
done
for prog in tests/test_fixtures tests/test_arrays tests/test_named examples/example; do
  name="$out/${prog##*/}-$mode"
  cobc -x -free -Wall -fstatic-call -I cobol/copy "cobol/$prog.cob" "${link[@]}" -o "$name"
done
"$out/test_fixtures-$mode" tests/fixtures/values.tsv
"$out/test_arrays-$mode"
"$out/test_named-$mode" tests/generated/named_numbers.tsv
"$out/example-$mode" > "$out/example-$mode.txt"
awk '
  $0 == "<!-- expected output of cobol/examples/example.cob -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' cobol/README.md > "$out/example-expected.txt"
test -s "$out/example-expected.txt"
diff -u "$out/example-expected.txt" "$out/example-$mode.txt"
