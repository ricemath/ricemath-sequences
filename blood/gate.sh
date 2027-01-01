#!/usr/bin/env bash
# Focused validation of the native Blood library and exact Rust reference replay.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
ulimit -v 8388608
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
for tool in blood cargo node python3; do
    if ! command -v "$tool" >/dev/null; then
        printf 'MISSING TOOL: %s\n' "$tool" >&2
        exit 1
    fi
done
mkdir -p target/blood
work=$(python3 -I - <<'PY'
from pathlib import Path
import shutil
import tempfile
root = Path.cwd()
source = root / 'blood'
work = Path(tempfile.mkdtemp(prefix='verify-', dir=root / 'target/blood'))
for path in source.rglob('*'):
    if '.blood' in path.parts or not path.is_file():
        continue
    target = work / path.relative_to(source)
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(path, target)
print(work)
PY
)
nice -n 10 cargo run --offline --locked --quiet --example blood_table -j 2 > target/blood/table.tsv
(
    cd "$work"
    nice -n 10 blood check
    nice -n 10 blood test
    nice -n 10 blood lint
    nice -n 10 blood build check.main -o ../replay
)
nice -n 10 node blood/check/replay-tests.mjs
printf 'Blood checks passed\n'
