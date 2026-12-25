#!/usr/bin/env bash
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the Python source package into a new virtual environment with no built C library,
# checks that the ctypes layer loads the module file, and runs the replay test on it.
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
shopt -s nullglob
archives=("$sdist_dir"/*.tar.gz)
shopt -u nullglob
[ "${#archives[@]}" -eq 1 ] || { echo "expected one .tar.gz in $sdist_dir, found ${#archives[@]}" >&2; exit 1; }
archive="${archives[0]}"
[ -f "$results" ] || { echo "results file missing: $results" >&2; exit 1; }

work="$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")"
trap 'rm -rf "$work"' EXIT
unset RICEMATH_SEQUENCES_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
venv_bin="$work/venv/bin"
if [ -d "$work/venv/Scripts" ]; then venv_bin="$work/venv/Scripts"; fi
py="$venv_bin/python"

if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  # maturin is a program and no Python module: build the wheel from the unpacked archive.
  mkdir -p "$work/src" "$work/wheels"
  tar -xzf "$archive" -C "$work/src"
  tree=("$work"/src/*/)
  (cd "${tree[0]}" && maturin build --release --offline -i "$py" --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index --find-links "$work/wheels" pyrmathsequences
fi

site="$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')"
if [ -e "$site/pyrmathsequences/_lib" ]; then
  echo "_lib/ exists in the install: $site/pyrmathsequences/_lib" >&2
  exit 1
fi

run="$work/run"
mkdir -p "$run"
cd "$run"
loaded="$("$py" -c '
import pyrmathsequences._native as native
print(native.LOADED_FROM)
')"
case "$loaded" in
  */pyrmathsequences/_native_pyo3*) ;;
  *) echo "the ctypes layer loaded $loaded, not the module file" >&2; exit 1 ;;
esac

RICEMATH_SEQUENCES_RESULTS="$results" "$py" -m pytest -c /dev/null -q -p no:cacheprovider \
  --import-mode=importlib "$root/python/tests/test_replay.py"
echo "sdist install check: ok ($archive)"
