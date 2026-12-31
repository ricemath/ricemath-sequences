#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.alire/bin:$HOME/.local/rlang/bin"
if [[ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]]; then
  export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/lib/gnat:$HOME/.local/share/gpr"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "${BASH_SOURCE[0]%/*}/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

# R and Rscript of $HOME/.local/rlang come first, but only for R itself. That folder also
# holds a compiler that must not replace the system one in the other steps.
RLANG_BIN="$HOME/.local/rlang/bin"
if [[ -x "$RLANG_BIN/Rscript" ]]; then
  R() { PATH="$RLANG_BIN:$PATH" "$RLANG_BIN/R" "$@"; }
  Rscript() { PATH="$RLANG_BIN:$PATH" "$RLANG_BIN/Rscript" "$@"; }
fi

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  if [[ "$1" == aunit ]]; then
    gprls -P aunit >/dev/null 2>&1 || fail "required tool aunit is not installed"
    return
  fi
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed target
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r target; do
    if [[ "$target" == "$1" ]]; then return 0; fi
  done <<< "$installed"
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in c++ cargo cc clang-tidy cobc cppcheck dotnet g++ gcc go gofumpt goimports java javac javadoc \
  golangci-lint gnat gprbuild gprls gnatformat gnatcheck gnatprove aunit mh_lint mh_metric mh_style mkoctfile nm node octave perl \
  perlcritic perltidy podchecker prove python3 R Rscript ruff \
  rustup staticcheck tsc; do
  require_tool "$tool"
done
require_target thumbv7em-none-eabihf
require_target wasm32-unknown-unknown
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "no tracked scratch or build files (git ls-files; the file list of a copy without git)"
scratch_bad=0
while IFS= read -r path; do
  case "$path" in
    *.orig | *.tmp | *.o | *.so | *.a | *.dll | *.exe | *.class | *.pyc | .grok-write-* | */.grok-write-*) bad=1 ;;
    .scratch*/* | */.scratch*/* | perl/blib/* | perl/pm_to_blib | perl/MYMETA.* | python/build/*) bad=1 ;;
    obj/* | */obj/*) bad=1 ;;
    *) bad=0 ;;
  esac
  if ((bad)); then
    printf 'gate: scratch or build file tracked: %s\n' "$path" >&2
    scratch_bad=1
  fi
done < <(if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then git ls-files; else find . -path ./target -prune -o -path ./.git -prune -o -type f -print | sed 's|^\./||'; fi)
if ((scratch_bad)); then fail "remove these files from git and keep them out (see .gitignore)"; fi

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
action_pattern='^[[:space:]]*(-[[:space:]]*)?uses:'
pinned_pattern='^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*@[[:xdigit:]]{40} # [^[:space:]].*$'
for workflow in .github/workflows/*.yml; do
  [[ -f "$workflow" ]] || continue
  while IFS= read -r line || [[ -n "$line" ]]; do
    if [[ "$line" =~ $action_pattern ]] && [[ ! "$line" =~ $pinned_pattern ]]; then
      fail "workflow action is not pinned by full commit hash: $workflow: $line"
    fi
  done < "$workflow"
done

step "workflows do not name retired macOS runners"
for workflow in .github/workflows/*.yml; do
  [[ -f "$workflow" ]] || continue
  if grep -n -E 'macos-1[34]([^0-9]|$)' "$workflow"; then
    fail "workflow names a retired macOS runner (use macos-15-intel or macos-15): $workflow"
  fi
done

step "source package workflows use the shared builder"
python3 -I - <<'PY'
from pathlib import Path
import re
for path in Path(".github/workflows").glob("*.yml"):
    text = path.read_text(encoding="utf-8")
    if re.search(r"\bmaturin\s+sdist\b", text):
        raise SystemExit(f"workflow runs maturin sdist directly: {path}")
print("source package workflows call the shared builder")
PY

step "wheels workflow: py-v tag publish job"
python3 -I - .github/workflows/wheels.yml <<'PY'
import re
import sys

path = sys.argv[1]
text = open(path, encoding='utf-8').read()


def fail(message):
    sys.exit(f'wheels workflow: {message}')


if not re.search(r'^  push:\n    tags: \["py-v\*"\]$', text, re.MULTILINE):
    fail('push must trigger on tags py-v*')
if re.search(r'"v\*"', text):
    fail('a v* tag trigger must not start the wheels workflow')
if 'workflow_dispatch' not in text:
    fail('workflow_dispatch trigger is missing')
jobs = re.split(r'^  (?=[a-z][a-z-]*:\n)', text.split('\njobs:\n', 1)[1], flags=re.MULTILINE)
blocks = {}
for job in jobs:
    if not job.strip():
        continue
    name = job.split(':', 1)[0]
    blocks[name] = job
if 'publish' not in blocks:
    fail('job publish is missing')
publish = blocks['publish']

def extra_only(block):
    names = re.findall(r'^\s+name: (.+)$', block.split('upload-artifact@', 1)[-1], re.MULTILINE) if 'upload-artifact@' in block else []
    return bool(names) and all(x.startswith('extra-') for x in names)


build_jobs = [name for name, block in blocks.items() if name != 'publish' and not extra_only(block)]
for need in ('sdist', 'freethreaded'):
    if need not in blocks or not extra_only(blocks[need]):
        fail(f'job {need} must exist and upload only artifacts named extra-')
needs = re.search(r'^    needs: (.+)$', publish, re.MULTILINE)
if not needs or not set(x.strip() for x in needs.group(1).strip('[]').split(',')) >= set(build_jobs):
    fail('publish must need the build jobs')
if not re.search(r'^    if: startsWith\(github\.ref, \'refs/tags/py-v\'\)$', publish, re.MULTILINE):
    fail('publish must run only on refs/tags/py-v')
if not re.search(r'^      name: pypi$', publish, re.MULTILINE):
    fail('publish environment must be pypi')
if not re.search(r'^      url: https://pypi\.org/p/pyrmathsequences$', publish, re.MULTILINE):
    fail('publish environment url must be https://pypi.org/p/pyrmathsequences')
if len(re.findall(r'id-token: write', text)) != 1 or 'id-token: write' not in publish:
    fail('id-token: write must appear only in the publish job')
if 'pyproject.toml' not in publish or 'py-v' not in publish:
    fail('publish must check the version against the py-v tag')
if 'pypa/gh-action-pypi-publish@' not in publish or 'packages-dir: dist' not in publish:
    fail('publish must upload dist with pypa/gh-action-pypi-publish')
for line in text.splitlines():
    if re.match(r'^\s*(-\s*)?uses:', line) and not re.search(r'@[0-9a-f]{40} # ', line):
        fail(f'action is not pinned to 40 hex characters: {line.strip()}')
print('wheels workflow: triggers, publish job, id-token scope and pins are correct')
PY

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import pathlib
import re
import sys


def require(condition, message):
    if not condition:
        sys.exit(f'release files: {message}')


try:
    citation = pathlib.Path('CITATION.cff').read_text(encoding='utf-8')
    zenodo = json.loads(pathlib.Path('.zenodo.json').read_text(encoding='utf-8'))
    fields = dict(re.findall(r'^([a-z-]+):\s*([^\n]*)$', citation, re.MULTILINE))
    require(fields.get('cff-version') == '1.2.0', 'cff-version must be 1.2.0')
    require(fields.get('license') == '"MIT OR Apache-2.0"', 'citation license differs')
    title = fields.get('title', '')
    if title.startswith('"'):
        title = json.loads(title)
    require(isinstance(title, str) and bool(title.strip()), 'citation title is missing')
    for field, value in re.findall(
        r'^\s*(?:-\s*)?(orcid|doi|date-released)\s*:\s*([^\n]*)$',
        citation, re.MULTILINE,
    ):
        require(value.strip() == '""', f'citation {field} must be empty')
    require(zenodo['title'] == title, 'titles differ')
    require(zenodo['license'] == 'MIT OR Apache-2.0', 'Zenodo license differs')
    for field in ('doi', 'publication_date'):
        require(zenodo[field] == '', f'Zenodo {field} must be empty')
    creators = zenodo['creators']
    require(isinstance(creators, list) and bool(creators), 'Zenodo creators are missing')
    for creator in creators:
        require(creator['orcid'] == '', 'creator orcid must be empty')
except (OSError, ValueError, KeyError, TypeError) as error:
    sys.exit(f'release files: {error}')
PY

step "Python version equals the crate version"
python3 -I - <<'PY'
import pathlib
import sys
import tomllib


def version(path, table):
    try:
        return tomllib.loads(pathlib.Path(path).read_text(encoding='utf-8'))[table]['version']
    except (OSError, ValueError, KeyError, TypeError) as error:
        sys.exit(f'package versions: cannot read the version of {path}: {error!r}')


crate = version('Cargo.toml', 'package')
python = version('python/pyproject.toml', 'project')
if python != crate:
    sys.exit(f'package versions: python/pyproject.toml has {python}, Cargo.toml has {crate}')
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = ('Cargo.toml', 'Cargo.toml.orig', 'Cargo.lock', '.cargo_vcs_info.json', 'README.md',
           'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE', 'PROVENANCE.md', 'CHANGELOG.md',
           'CITATION.cff')
FOLDERS = ('src/', 'tests/', 'examples/')
EXTRA = ()
REQUIRED = ('Cargo.toml', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'src/lib.rs')
LIMIT = 5_000_000


def fail(message):
    sys.exit(f'crates.io package: {message}')


def allowed(path):
    return (path in ALLOWED or path.startswith(FOLDERS)
            or any(path == e or (e.endswith('/') and path.startswith(e)) for e in EXTRA))


try:
    root = pathlib.Path.cwd()
    run = subprocess.run(
        ['cargo', 'package', '--list', '--allow-dirty', '--offline', '--config',
         f"patch.crates-io.ricemath-core.path='{root / 'vendor/generated/num-core'}'"],
                         capture_output=True, text=True, check=False)
except OSError as error:
    fail(f'cargo package --list cannot run: {error}')
if run.returncode != 0:
    fail(f'cargo package --list failed: {run.stderr.strip()}')
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f'path is not allowed in the package: {path}')
for path in REQUIRED:
    if path not in paths:
        fail(f'required path is not in the package: {path}')
handle, archive = tempfile.mkstemp(suffix='.tar.gz')
os.close(handle)
try:
    with tarfile.open(archive, 'w:gz') as tar:
        for path in paths:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f'archive is {size} bytes, more than {LIMIT}')
print(f'crates.io package: {len(paths)} files, archive {size} bytes')
PY

step "crates.io package: tests run from the unpacked package (no python3, node or git)"
python3 -I - <<'PY'
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

root = pathlib.Path.cwd()
work = pathlib.Path(tempfile.mkdtemp(prefix='package-test-'))
try:
    run = subprocess.run(
        ['cargo', 'package', '--no-verify', '--allow-dirty', '--offline', '--config',
         f"patch.crates-io.ricemath-core.path='{root / 'vendor/generated/num-core'}'"],
        capture_output=True, text=True, check=False)
    if run.returncode != 0:
        sys.exit(f'package test: cargo package failed: {run.stderr.strip()}')
    crates = sorted((root / 'target' / 'package').glob('ricemath-sequences-*.crate'))
    if len(crates) != 1:
        sys.exit(f'package test: expected one .crate file, found {len(crates)}')
    unpacked = work / 'unpacked'
    unpacked.mkdir()
    with tarfile.open(crates[0]) as tar:
        tar.extractall(unpacked, filter='data')
    folders = [p for p in unpacked.iterdir() if p.is_dir()]
    if len(folders) != 1:
        sys.exit('package test: the package has not one top folder')
    bin_dir = work / 'bin'
    bin_dir.mkdir()
    for name in ('cargo', 'rustc', 'cc', 'gcc', 'ld', 'as', 'ar'):
        found = shutil.which(name)
        if found:
            os.symlink(found, bin_dir / name)
    for name in ('python3', 'node', 'git'):
        script = bin_dir / name
        script.write_text(f'#!/bin/sh\necho "{name} is not available in the package test" >&2\nexit 127\n')
        script.chmod(0o755)
    env = dict(os.environ)
    env['PATH'] = str(bin_dir)
    env['CARGO_TARGET_DIR'] = str(root / 'target' / 'package-test')
    # A kept build would bake the folder of an older run into the tests (CARGO_MANIFEST_DIR).
    shutil.rmtree(root / 'target' / 'package-test', ignore_errors=True)
    test = subprocess.run(
        ['cargo', 'test', '--offline', '--config',
         f"patch.crates-io.ricemath-core.path='{root / 'vendor/generated/num-core'}'"],
        cwd=folders[0], env=env, capture_output=True, text=True, check=False)
    total = sum(int(n) for n in re.findall(r'test result: ok\. (\d+) passed', test.stdout))
    if test.returncode != 0:
        print(test.stdout)
        print(test.stderr, file=sys.stderr)
        sys.exit('package test: cargo test failed in the unpacked package')
    print(f'package test: {total} tests passed in the unpacked package')
    if total == 0:
        sys.exit('package test: no test ran')
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "sources and methods register (standard-library check)"
python3 -I tools/bibliography.py --check

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "third-party notices: NOTICE holds the licence texts of the compiled crates; npm, C and Go carry NOTICE (standard-library check)"
python3 -I tools/third_party_notices.py --check
python3 -I - <<'PY'
from pathlib import Path
root = Path(".")
notice = (root / "NOTICE").read_bytes()
assert (root / "go/NOTICE").read_bytes() == notice, "go/NOTICE differs from NOTICE"
assert '"NOTICE"' in (root / "wasm/js/package.json").read_text(), "npm package does not list NOTICE"
assert "NOTICE" in (root / "wasm/build-npm.sh").read_text(), "wasm/build-npm.sh does not copy NOTICE"
assert "NOTICE" in (root / ".github/workflows/c-release.yml").read_text(), "C archive does not carry NOTICE"
print("NOTICE is the same in go/, the npm package and the C archive")
PY

step "user text: no plan row, no task name in pages, citations or doc comments (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "user pages: plain words, Languages line, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "GitHub workflow action pins: no old publish pin, every uses sha is 40 hex (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm workflow: publish only from tag npm-v* in environment npm; a manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

# Check XLL prerequisites before compilation, after the common preflight checks.
for tool in x86_64-w64-mingw32-gcc wine; do
  require_tool "$tool"
done
require_target x86_64-pc-windows-gnu

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

# A test that starts another program fails in the gate when the program is missing.
export RICEMATH_REPO_TESTS=1

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report equals docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet ./...)
for f in go/testdata/fixtures/*; do
  if ! cmp -s "$f" "tests/fixtures/$(basename "$f")"; then
    echo "fixture copy differs: $f and tests/fixtures/$(basename "$f")" >&2
    exit 1
  fi
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && golangci-lint run --allow-serial-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/sequences
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

# Ada objects and reports stay under target/ada.
export RICEMATH_ADA_OBJ="$PWD/target/ada"
step "Ada: build with warnings as errors (ada/)"
gprbuild -j2 -p -q -P ada/ricemath_sequences.gpr
step "Ada: gnatformat --check"
gnatformat --check -P ada/ricemath_sequences.gpr
step "Ada: gnatcheck"
# gnatcheck -q prints nothing on a rule violation; the findings go to gnatcheck.out
# in the object folder. Delete the old file first so no old finding is printed.
GNATCHECK_OUT="$RICEMATH_ADA_OBJ/lib/gnatcheck.out"
rm -f "$GNATCHECK_OUT"
gnatcheck_log="$(mktemp)"
if ! gnatcheck -q -P ada/ricemath_sequences.gpr -rules -from="$PWD/ada/gnatcheck.rules" >"$gnatcheck_log" 2>&1; then
  cat "$gnatcheck_log"
  rm -f "$gnatcheck_log"
  if [[ -f "$GNATCHECK_OUT" ]] && grep -E '^[^[:space:]:]+:[0-9]+:[0-9]+:' "$GNATCHECK_OUT" >&2; then
    printf 'gate: gnatcheck findings above (file:line:column, from %s)\n' "$GNATCHECK_OUT" >&2
  else
    printf 'gate: gnatcheck failed and %s has no file:line:column finding (looked for %s)\n' "$GNATCHECK_OUT" "$GNATCHECK_OUT" >&2
  fi
  fail "gnatcheck found rule violations"
fi
cat "$gnatcheck_log"
rm -f "$gnatcheck_log"
step "Ada: gnatprove level 2 on the SPARK units"
gnatprove -j2 -P ada/ricemath_sequences.gpr --level=2 --checks-as-errors=on --report=fail -q
step "Ada: AUnit tests for Float and Long_Float"
gprbuild -j2 -p -q -P ada/tests/tests.gpr
"$RICEMATH_ADA_OBJ/tests/test_main"
step "Ada: build the example"
gprbuild -j2 -p -q -P ada/examples/example.gpr

PERL_FILES=$(find perl \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) 2>/dev/null | sort || true)
PM_FILES=$(find perl -name '*.pm' 2>/dev/null | sort || true)
step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
for f in $PM_FILES; do
  pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$pod_out"; exit 1; }
  if printf '%s\n' "$pod_out" | grep -Eq 'WARNING|ERROR'; then printf '%s\n' "$pod_out"; exit 1; fi
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
bad_nc=$(grep -nE '##[[:space:]]*no[[:space:]]+critic' $PERL_FILES 2>/dev/null | grep -vE '## no critic \([A-Za-z:]+\) -- .+' || true)
if [ -n "$bad_nc" ]; then printf '%s\n' "$bad_nc"; exit 1; fi
for f in $PERL_FILES; do perlcritic --profile perl/.perlcriticrc "$f"; done
step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
step "Perl: standalone CPAN tarball smoke check (metadata, unpack, make test)"
prove -I perl/lib perl/t/21-dist.t
step "Perl: tests under prove"
prove -I perl/lib -r perl/t

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-sequences-capi
mkdir -p target/capi

step "C library: header names equal the exported symbols"
diff -u <(sed -nE 's/^[^#]* (rm_sequences_[a-z0-9_]+)\(.*/\1/p' capi/include/ricemath_sequences.h | sort) \
  <(nm -D --defined-only target/release/libricemath_sequences_capi.so | awk '$3 ~ /^rm_sequences_/ {print $3}' | sort)

step "C library: header is valid C99 and C++11"
printf '#include "ricemath_sequences.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -x c -fsyntax-only -
printf '#include "ricemath_sequences.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -x c++ -fsyntax-only -

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_sequences_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke
cc -std=c99 -Wall -Wextra -Werror -pedantic -U__SIZEOF_INT128__ -I capi/include capi/tests/smoke.c target/release/libricemath_sequences_capi.a -ldl -lpthread -lm -o target/capi/smoke-no-int128 && target/capi/smoke-no-int128

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c \
  target/release/libricemath_sequences_capi.a -ldl -lpthread -lm -o target/capi/example-static
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c \
  -L target/release -lricemath_sequences_capi -Wl,-rpath,'$ORIGIN/../release' -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example-expected.txt
test -s target/capi/example-expected.txt
target/capi/example-static > target/capi/example-static.txt
target/capi/example-shared > target/capi/example-shared.txt
diff -u target/capi/example-expected.txt target/capi/example-static.txt
diff -u target/capi/example-expected.txt target/capi/example-shared.txt

step "C library: parts list and pkg-config file of the C package"
sbom_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-sequences-capi "$sbom_dir/capi.cdx.json"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"]' "$sbom_dir/capi.cdx.json"
pc_dir=$(mktemp -d)
mkdir -p "$pc_dir/include" "$pc_dir/lib"
cp capi/include/ricemath_sequences.h "$pc_dir/include/"
cp target/release/libricemath_sequences_capi.so "$pc_dir/lib/"
python3 -I tools/c_pkg_config.py "$pc_dir" ricemath_sequences_capi
# shellcheck disable=SC2046
PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" cc -std=c99 capi/examples/example.c \
  $(PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" pkg-config --cflags --libs ricemath_sequences_capi) \
  -Wl,-rpath,"$pc_dir/lib" -o "$pc_dir/example"
"$pc_dir/example" | diff -u target/capi/example-expected.txt -

step "basics: files, versions, workflows, links, words, package (standard-library check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

# Criterion 3: this step builds r/ and runs testthat. A green gate ends with GATE GREEN.
step "R: install the package r/ over the C library and run testthat (fixture replay)"
mkdir -p target/rlib
RICEMATH_CAPI_LIB="$PWD/target/release/libricemath_sequences_capi.a" R CMD INSTALL --no-docs --library=target/rlib r
R_LIBS="$PWD/target/rlib" Rscript -e 'library(testthat); library(ricemathsequences); test_dir("r/tests/testthat", package = "ricemathsequences", stop_on_failure = TRUE)'

step "COBOL: GnuCOBOL 3 or later is installed"
cobc_version=$(cobc --version | sed -nE '1s/.* ([0-9]+)\.[0-9]+.*/\1/p')
[[ "${cobc_version:-0}" -ge 3 ]] || fail "cobc must be GnuCOBOL 3 or later"
step "COBOL: tests and example over the static library (cobol/)"
bash cobol/build.sh static
step "COBOL: tests and example over the shared library (cobol/)"
bash cobol/build.sh shared

step "Fortran: gfortran and fpm are installed"
gate_path="$PATH"
export PATH="$HOME/.local/rlang/bin:$PATH"
command -v gfortran >/dev/null || fail "gfortran is missing"
command -v fpm >/dev/null || fail "fpm is missing"
step "Fortran: build, replay test and example over the shared library (fortran/)"
bash fortran/check.sh
export PATH="$gate_path"

step "Python: ruff check and format of python/ (ruff.toml, all rules)"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python

step "Python: pyo3 module pyrmathsequences._native_pyo3 (python/pyo3): fmt, clippy, build"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 \
  --all-targets -- -D warnings
! grep -rn 'unsafe' python/pyo3/src || fail "python/pyo3/src contains unsafe"
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
export RICEMATH_SEQUENCES_PYO3="$PWD/target/pyo3/release/lib_native_pyo3.so"

step "Python: pytest of python/tests over the C library and the pyo3 module"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-sequences-wasm --example fixture_results > target/python/fixture_results.tsv
export RICEMATH_SEQUENCES_RESULTS="$PWD/target/python/fixture_results.tsv"
PYTHONPATH="$PWD/python${PYTHONPATH:+:$PYTHONPATH}" python3 -m pytest -c /dev/null -q -p no:cacheprovider --durations=0 python/tests

step "Python: pytest of python/pyo3/tests"
PYTHONPATH="$PWD/python${PYTHONPATH:+:$PYTHONPATH}" python3 -m pytest -c /dev/null -q -p no:cacheprovider --durations=0 python/pyo3/tests

step "Python: maturin wheel build, install, pyrmathsequences._native_pyo3 import and replay"
if python3 -c 'import setuptools, wheel' >/dev/null 2>&1; then
  command -v maturin >/dev/null || fail "required tool maturin is missing (it builds the pyo3 wheel)"
  bash tools/python/stage_licences.sh
  rm -rf target/wheels target/wheel-venv target/wheel-run
  # maturin reads python/pyproject.toml ([tool.maturin]) next to the --manifest-path crate.
  maturin build --quiet --release --offline --locked $J -i python3 --manifest-path python/pyo3/Cargo.toml \
    --target-dir target/pyo3 --out target/wheels
  python3 -I tools/python/check_wheel_licences.py target/wheels
  shopt -s nullglob
  wheels=(target/wheels/*.whl)
  shopt -u nullglob
  [ "${#wheels[@]}" -eq 1 ] || fail "expected exactly one wheel, found ${#wheels[@]}"
  wheel_file="$PWD/${wheels[0]}"
  [[ "$(basename "$wheel_file")" =~ ^pyrmathsequences-0\.1\.2-cp311-abi3-[A-Za-z0-9_.]+\.whl$ ]] || fail "wrong wheel name: $wheel_file"
  python3 -I - "$wheel_file" <<'PY'
import sys
import zipfile
from pathlib import Path
wheel = zipfile.ZipFile(sys.argv[1])
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    members = [m for m in wheel.namelist() if m.endswith(".dist-info/licenses/" + name)]
    assert len(members) == 1, f"wheel has {len(members)} copies of {name}"
    assert wheel.read(members[0]) == Path(name).read_bytes(), f"wheel {name} differs from {name}"
print("wheel carries LICENSE-MIT, LICENSE-APACHE and NOTICE equal to the root files")
PY
  python3 -I - <<'PY'
from pathlib import Path

for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    (Path("python") / name).unlink(missing_ok=True)
PY
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$wheel_file"
  mkdir -p target/wheel-run
  venv_python="$PWD/target/wheel-venv/bin/python"
  (
    cd target/wheel-run
    unset RICEMATH_SEQUENCES_LIB RICEMATH_SEQUENCES_PYO3 PYTHONPATH
    installed="$("$venv_python" -c 'import pyrmathsequences; print(pyrmathsequences._backend.__file__)')"
    [[ "$installed" == "$OLDPWD/target/wheel-venv/"*/pyrmathsequences/_native_pyo3* ]] \
      || fail "pyrmathsequences uses $installed, not pyrmathsequences._native_pyo3 of the wheel"
    RICEMATH_SEQUENCES_WHEEL="$wheel_file" "$venv_python" -m pytest -c /dev/null -q -p no:cacheprovider \
      --import-mode=importlib --durations=0 \
      "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py"
  )
else
  echo "SKIPPED: setuptools or wheel is not installed"
fi

step "Python: keep.rs matches the C header"
python3 -I tools/gen_keep.py --check

step "Python: free-threaded feature checks with the normal Python"
cargo check --offline --locked $J --no-default-features --features free-threaded \
  --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3

step "Python: source package contents, install without a C library, replay"
rm -rf target/sdist-out
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
bash tools/python/sdist_build.sh target/sdist-out
python3 -I - <<'PY'
from pathlib import Path
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    assert (Path("python") / name).read_bytes() == Path(name).read_bytes(), f"python/{name} was not restored"
print("source package builder restored Python licence copies")
PY
python3 -I - target/sdist-out <<'PY'
import sys
import tarfile
from pathlib import Path

archives = list(Path(sys.argv[1]).glob('*.tar.gz'))
if len(archives) != 1:
    sys.exit(f'source package: expected one archive, found {len(archives)}')
with tarfile.open(archives[0]) as tar:
    names = [m.name.split('/', 1)[1] for m in tar.getmembers() if '/' in m.name]
bad = [n for n in names if n.endswith(('.so', '.dylib', '.dll', '.a', '.lib', '.pyd'))]
if bad:
    sys.exit(f'source package holds built files: {bad}')
need = ['Cargo.toml', 'Cargo.lock', 'src/lib.rs', 'capi/Cargo.toml', 'capi/src/lib.rs',
        'python/pyo3/Cargo.toml', 'python/pyo3/Cargo.lock', 'python/pyo3/src/lib.rs',
        'python/pyo3/src/keep.rs']
missing = [n for n in need if n not in names]
if missing:
    sys.exit(f'source package misses: {missing}')
for name in ('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'):
    if names.count(name) != 1:
        sys.exit(f'source package has {names.count(name)} root copies of {name}')
print('source package: Rust sources, lock files and licence files are in; no built library')
PY
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-sequences-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_sequences_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs target/wasm/ricemath_sequences_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-sequences-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_sequences_wasm.wasm target/wasm/fixture_results.tsv
node wasm/tests/named.mjs target/wasm/ricemath_sequences_wasm.wasm
node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_sequences_wasm.wasm > target/wasm/example.txt
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example-expected.txt
test -s target/wasm/example-expected.txt
diff -u target/wasm/example-expected.txt target/wasm/example.txt

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PY'
import pathlib
import re
for path in pathlib.Path('matlab').rglob('*.m'):
    for line in path.read_text().splitlines():
        if 'mh:ignore_style' in line and not re.search(r'mh:ignore_style\s+--\s+\S', line):
            raise SystemExit(f'{path}: style suppression needs a reason')
        if 'pragma Justify' in line and not re.search(r'Justify\([^,]+,\s*"[^"]+",\s*"\s*[^"\s][^"]*"\)', line):
            raise SystemExit(f'{path}: metric suppression needs a reason')
PY
for tool in mh_style mh_lint mh_metric; do
  if [ "$tool" = mh_metric ]; then "$tool" --ci matlab/; else "$tool" matlab/; fi
done
step "MATLAB: MEX gateway C lint"
OCT_INC=$(mkoctfile -p OCTINCLUDEDIR)
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
M_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
gcc -std=c99 $M_WARN $M_INC -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC -I "$OCT_INC" -i "$OCT_INC" --language=c -U__cplusplus '-D__has_builtin(x)=0' matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-sequences-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sequences_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sequences_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-sequences-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_SEQUENCES_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs functions-json --check; fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PY_EXCEL'
import pathlib
import re
for path in sorted(pathlib.Path('excel').rglob('*')):
    if path.suffix not in {'.ts', '.js', '.mjs'}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if 'eslint-disable' in line and not re.fullmatch(
            r'\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*', line
        ):
            raise SystemExit(f'{path}:{number}: eslint-disable needs a rule and -- reason')
PY_EXCEL
require_tool eslint
require_tool prettier
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then node excel/tools/addin.mjs check-manifest; fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_SEQUENCES_WASM="$PWD/target/wasm/ricemath_sequences_wasm.wasm" \
  RICEMATH_SEQUENCES_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
  node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs build target/excel/dist; fi

# End the Excel block before the independent native XLL checks.
printf '\n'
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_sequences_capi.a"
step "XLL: capi static library (windows-gnu)"
if true; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-sequences-capi
fi
step "XLL: cross build with -Werror"
if true; then
  mkdir -p target/xll
  XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-sequences-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -n 1)
  [ -n "$XLL_NATIVE" ] || XLL_NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"
  # shellcheck disable=SC2086
  $XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_sequences.xll
  # shellcheck disable=SC2086
  $XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/docs.c "$XLL_LIB" $XLL_NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if true; then
  XLL_MINGW_INC=$("$XLL_CC" -print-file-name=include)/../../../../x86_64-w64-mingw32/include
  [ -d "$XLL_MINGW_INC" ] || XLL_MINGW_INC=/usr/x86_64-w64-mingw32/include
  if command -v clang-tidy >/dev/null 2>&1; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c -- --target=x86_64-w64-mingw32 -isystem "$XLL_MINGW_INC" -std=c11 -Icapi/include -Iexcel-xll/src
  else fail "clang-tidy is not installed"; fi
  if command -v cppcheck >/dev/null 2>&1; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c
  else fail "cppcheck is not installed"; fi
fi
step "XLL: UDF harness under wine"
if true; then
  cargo run --offline --locked $J --quiet -p ricemath-sequences-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_sequences.xll target/xll/fixture_results.tsv tests/fixtures
fi

step "Java: javac -Xlint:all -Werror, plain tests with the C library, javadoc -Xdoclint:all"
rm -rf target/java
mkdir -p target/java/main target/java/test target/java/doc
javac --release 22 -Xlint:all -Werror -d target/java/main $(find java/src/main -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp target/java/main -d target/java/test $(find java/src/test -name '*.java' | sort)
for jtest in CoverageTest ReplayTest NamedTest ErrorTest ThreadTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.sequences.lib="$PWD/target/release/libricemath_sequences_capi.so" \
    -cp target/java/main:target/java/test "com.ricemath.sequences.$jtest"
done
javadoc -quiet -Xdoclint:all -Werror -d target/java/doc $(find java/src/main -name '*.java' | sort)

step "Java: jar with the C library, replay from the jar, pom.xml and maven.yml checks"
node --test java/tools/check_maven.test.mjs
python3 -I java/tools/check_maven.py java/pom.xml Cargo.toml .github/workflows/maven.yml
rm -rf target/jarcheck
mkdir -p target/jarcheck/classes target/jarcheck/tests "target/jarcheck/native/$(java -XshowSettings:properties -version 2>&1 | awk '/os.name/{o=$NF} /os.arch/{a=$NF} END{o=tolower(o); sub(/^mac.*/,"macos",o); if(o!="macos")o="linux"; if(a=="amd64")a="x86_64"; if(a=="arm64")a="aarch64"; print o "-" a}')"
JPLAT=$(ls target/jarcheck/native)
cp target/release/libricemath_sequences_capi.so "target/jarcheck/native/$JPLAT/"
javac --release 22 -Xlint:all -Werror -d target/jarcheck/classes $(find java/src/main -name '*.java' | sort)
jar --create --file target/jarcheck/ricemath-sequences.jar -C target/jarcheck/classes . -C target/jarcheck native
javac --release 22 -Xlint:all -Werror -cp target/jarcheck/ricemath-sequences.jar -d target/jarcheck/tests $(find java/src/test -name '*.java' | sort)
for jtest in CoverageTest ReplayTest NamedTest ErrorTest ThreadTest; do
  env -u RICEMATH_SEQUENCES_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED \
    -cp target/jarcheck/ricemath-sequences.jar:target/jarcheck/tests "com.ricemath.sequences.$jtest"
done

step "C#: dotnet build with no package source, dotnet format, replay and error tests"
rm -rf target/csharp
mkdir -p target/csharp/nosource
CS_NOSRC="-p:RestoreSources=$PWD/target/csharp/nosource"
dotnet build csharp/src -c Release --nologo -o target/csharp/lib "$CS_NOSRC"
dotnet build csharp/tests -c Release --nologo -o target/csharp/tests "$CS_NOSRC"
dotnet format csharp/src/RiceMath.Sequences.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.Sequences.Tests.csproj --verify-no-changes --no-restore
bash csharp/tools/run_tests.sh
if git ls-files csharp | grep -E '(^|/)(obj|bin)/' >/dev/null; then fail "csharp obj/ or bin/ files are tracked"; fi

step "C#: dotnet pack for this platform, replay from the local package folder, version check"
case "$(uname -m)" in aarch64|arm64) CS_RID=linux-arm64 ;; *) CS_RID=linux-x64 ;; esac
rm -rf target/nuget target/nuget-staging target/nuget-replay
mkdir -p "target/nuget-staging/$CS_RID/native"
cp target/release/libricemath_sequences_capi.so "target/nuget-staging/$CS_RID/native/"
bash csharp/tools/pack.sh target/nuget-staging target/nuget
bash csharp/tools/replay_package.sh target/nuget target/nuget-replay
python3 -I csharp/tools/check_nuget.py Cargo.toml .github/workflows/nuget.yml
step "C#: dotnet pack, package checks, replay from the local package folder (csharp/pack.sh)"
bash csharp/pack.sh
if git ls-files csharp | grep -E '(^|/)(obj|bin)/' >/dev/null; then fail "csharp obj/ or bin/ files are tracked"; fi
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

echo
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
