#!/usr/bin/env bash
# Visual Basic package gate: build the C library, build the VB projects, run the tests and the page example.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-sequences-capi
LIB="$PWD/target/release/libricemath_sequences_capi.so"
[ -f "$LIB" ] || { echo "ERROR: Visual Basic: $LIB was not built" >&2; exit 1; }

# The replay data is the committed table that the C# replay reads (tests/fixtures/values.tsv);
# no command writes it, so nothing is generated here.
[ -f tests/fixtures/values.tsv ] || { echo "ERROR: Visual Basic: tests/fixtures/values.tsv is missing" >&2; exit 1; }

OUT=target/vb
rm -rf "$OUT"
mkdir -p "$OUT/nosrc" "$OUT/example"
NOSRC="-p:RestoreSources=$PWD/$OUT/nosrc"

# The example and its output come from the page.
python3 -I - vb/README.md vb/example/Program.vb "$OUT/example/expected.txt" <<'PY'
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
sec = text.split("\n## Example\n", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```vb\n(.*?)```", sec, re.S)
out = re.search(r"Output:\s*\n+```text\n(.*?)```", sec, re.S)
if not code or not out:
    sys.exit("ERROR: Visual Basic: the page has no example or no output block")
if open(sys.argv[2], encoding="utf-8").read() != code.group(1):
    sys.exit("ERROR: Visual Basic: vb/example/Program.vb differs from the page example")
open(sys.argv[3], "w", encoding="utf-8").write(out.group(1))
PY

dotnet build vb/tests/RiceMath.Sequences.Vb.Tests.vbproj -c Release --nologo -warnaserror "$NOSRC" -o "$OUT/tests"
dotnet build vb/example/Example.vbproj -c Release --nologo -warnaserror "$NOSRC" -o "$OUT/example/bin"

export RICEMATH_SEQUENCES_LIB="$LIB"
dotnet "$OUT/tests/RiceMath.Sequences.Vb.Tests.dll"
dotnet "$OUT/example/bin/Example.dll" > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt" || { echo "ERROR: Visual Basic: the example output differs from the page" >&2; exit 1; }
echo "Visual Basic: tests and the page example passed"
