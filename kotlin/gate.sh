#!/usr/bin/env bash
# Kotlin package gate: build the C library, compile Java and Kotlin, run the tests and the page example.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "ERROR: Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "ERROR: Kotlin: java is not installed" >&2; exit 1; }
KOTLINC_REAL="$(readlink -f "$(command -v kotlinc)")"
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "ERROR: Kotlin: kotlin-stdlib.jar is not in ../lib beside $KOTLINC_REAL" >&2; exit 1; }
STDLIB="$(cd "$(dirname "$STDLIB")" && pwd)/kotlin-stdlib.jar"

cargo build --release --offline --locked -p ricemath-sequences-capi
LIB="$PWD/target/release/libricemath_sequences_capi.so"
[ -f "$LIB" ] || { echo "ERROR: Kotlin: $LIB was not built" >&2; exit 1; }

# The replay data is the committed table that the Java replay reads (tests/fixtures/values.tsv);
# no command writes it, so nothing is generated here.
[ -f tests/fixtures/values.tsv ] || { echo "ERROR: Kotlin: tests/fixtures/values.tsv is missing" >&2; exit 1; }

OUT=target/kotlin
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/main" "$OUT/test" "$OUT/example"
javac --release 22 -Xlint:all -Werror -d "$OUT/java" $(find java/src/main -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/main" $(find kotlin/src/main -name '*.kt' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" -d "$OUT/test" $(find kotlin/src/test -name '*.kt' | sort)

CP="$OUT/java:$OUT/main:$OUT/test:$STDLIB"
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.sequences.lib="$LIB" -cp "$1" "${@:2}"
}
for t in coverage replay errors page; do
  run "$CP" TestMainKt "$t"
done

# The example and its output come from the page.
python3 -I - kotlin/README.md "$OUT/example/Example.kt" "$OUT/example/expected.txt" <<'PY'
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
sec = text.split("\n## Example\n", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```kotlin\n(.*?)```", sec, re.S)
out = re.search(r"Output:\s*\n+```text\n(.*?)```", sec, re.S)
if not code or not out:
    sys.exit("ERROR: Kotlin: the page has no example or no output block")
open(sys.argv[2], "w", encoding="utf-8").write(code.group(1))
open(sys.argv[3], "w", encoding="utf-8").write(out.group(1))
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" -d "$OUT/example/classes" "$OUT/example/Example.kt"
run "$OUT/java:$OUT/main:$OUT/example/classes:$STDLIB" ExampleKt > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt" || { echo "ERROR: Kotlin: the example output differs from the page" >&2; exit 1; }
echo "Kotlin: tests and the page example passed"
