#!/usr/bin/env bash
# Gate of the Swift package: build with warnings as errors, run the tests, run the page example.
set -euo pipefail
d="${BASH_SOURCE[0]%/*}"; [ "$d" = "${BASH_SOURCE[0]}" ] && d=.
cd "$d/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

OUT="$PWD/target/swift"
cargo build --release --offline --locked -p ricemath-sequences-capi
LIBDIR="$PWD/target/release"
test -f "$LIBDIR/libricemath_sequences_capi.so" || { echo "Swift: the C library was not built"; exit 1; }

# The replay data is the table that the Java replay reads: tests/fixtures/values.tsv, in the repository.
test -s tests/fixtures/values.tsv || { echo "Swift: tests/fixtures/values.tsv is missing"; exit 1; }

LINK=(-Xlinker -L"$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")
mkdir -p "$OUT"
LOG="$OUT/test.log"
# pipefail makes a failed test fail the gate.
swift test --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}" 2>&1 | tee "$LOG"
# The XCTest summary line is "Executed N tests"; the last such line is the total.
N=$(grep -E 'Executed [0-9]+ tests?,' "$LOG" | tail -1 | sed -E 's/.*Executed ([0-9]+) tests?,.*/\1/')
if [ -z "${N:-}" ] || [ "$N" -lt 1 ]; then echo "Swift: no test was executed"; exit 1; fi
if grep -E "Test Case .* skipped|[1-9][0-9]* tests? skipped" "$LOG"; then
  echo "Swift: a test was skipped"; exit 1
fi
echo "Swift: $N tests executed"

# The example of the page: take it and its output from swift/README.md, run it, compare.
python3 -I - "$OUT" <<'PY'
import pathlib, re, sys
out = pathlib.Path(sys.argv[1]) / "example"
page = pathlib.Path("swift/README.md").read_text(encoding="utf-8")
code = re.search(r"```swift\n(import RiceMathSequences\n.*?)```", page, re.S)
want = re.search(r"\nOutput:\n\n```text\n(.*?)```", page, re.S)
if not code or not want:
    sys.exit("Swift: the page has no complete example with its output")
(out / "Sources/Example").mkdir(parents=True, exist_ok=True)
(out / "Sources/Example/main.swift").write_text(code.group(1), encoding="utf-8")
(out / "want.txt").write_text(want.group(1), encoding="utf-8")
root = pathlib.Path("swift").resolve()
(out / "Package.swift").write_text(
    '// swift-tools-version:6.0\nimport PackageDescription\n'
    'let package = Package(name: "PageExample",\n'
    f'  dependencies: [.package(path: "{root}")],\n'
    '  targets: [.executableTarget(name: "Example", dependencies: '
    '[.product(name: "RiceMathSequences", package: "swift")])],\n'
    '  swiftLanguageModes: [.v6])\n', encoding="utf-8")
PY
cmp swift/Sources/RiceMathSequencesExample/main.swift "$OUT/example/Sources/Example/main.swift" \
  || { echo "Swift: the program RiceMathSequencesExample differs from the page"; exit 1; }
swift build --package-path "$OUT/example" --scratch-path "$OUT/example-build" -Xswiftc -warnings-as-errors "${LINK[@]}"
"$OUT/example-build/debug/Example" > "$OUT/example/got.txt"
diff -u "$OUT/example/want.txt" "$OUT/example/got.txt" || { echo "Swift: the output of the example differs from the page"; exit 1; }
echo "Swift: the example of the page ran and its output equals the page"
