#!/usr/bin/env bash
# Offline Blood verification: fresh table, fresh copy of blood/, check, test, lint, build and replay.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/../.."
missing=0
for tool in blood cargo node python3; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    printf 'MISSING TOOL: %s\n' "$tool" >&2
    missing=1
  fi
done
[ "$missing" -eq 0 ] || exit 1
python3 -I - <<'PY'
from pathlib import Path
import shutil
out = Path("target/blood")
if out.exists():
    shutil.rmtree(out)
out.mkdir(parents=True)
shutil.copytree("blood", out / "work", ignore=shutil.ignore_patterns(".blood"))
PY
want=$(python3 -I tools/blood/check_sources.py)
case "$want" in '' | *[!0-9]*) echo "Blood: bad test count: $want" >&2; exit 1 ;; esac
[ "$want" -gt 0 ] || { echo "Blood: no test found" >&2; exit 1; }
nice -n 10 cargo run --offline --locked --quiet -j 2 --example blood_table > target/blood/table.tsv
blood_run() { (cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood "$@"); }
blood_run check # compiles every member, including bench/; no benchmark runs and no time is compared
[ -f target/blood/work/bench/package.blood ] || { echo "Blood: bench member missing" >&2; exit 1; }
test_start=$SECONDS
summary=$(blood_run test 2>&1) || { printf '%s\n' "$summary" >&2; exit 1; }
printf '%s\n' "$summary"
printf 'Blood native tests: %s seconds\n' "$((SECONDS - test_start))"
line=$(grep -E 'picked=[0-9]+ executed=[0-9]+ passed=[0-9]+ failed=0 skipped=0 refused=0' <<<"$summary" | tail -n 1 || true)
exact="picked=$want executed=$want passed=$want failed=0 skipped=0 refused=0"
if [[ "$line" != *"$exact"* ]] || grep -q 'cached' <<<"$summary"; then
  echo "Blood: test summary is not '$exact'" >&2
  exit 1
fi
blood_run lint
blood_run build check.main -o ../replay
blood_run build example.main -o ../example-run
python3 -I tools/blood/check_page.py names
target/blood/example-run > target/blood/example.out
python3 -I tools/blood/check_page.py example target/blood/example.out
lines=$(grep -c '' target/blood/table.tsv)
out=$(target/blood/replay target/blood/table.tsv) || { printf '%s\n' "$out" >&2; exit 1; }
printf '%s\n' "$out"
[ "$out" = "Compared $lines lines" ] || { echo "Blood: replay count differs from $lines" >&2; exit 1; }
node blood/check/replay-tests.mjs target/blood/replay target/blood/table.tsv
echo "Blood checks passed"
