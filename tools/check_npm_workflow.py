"""Gate check of .github/workflows/npm.yml (standard library only).

Run as: python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml
        python3 -I tools/check_npm_workflow.py --self-test

Rules (a fault prints `check_npm_workflow: <path>:<line>: <rule>` and the check exits 1):
R1 every `npm publish` line without `--dry-run` sits in a job whose `if:` requires
   github.ref_type == 'tag' and a tag starting with npm-v, so it cannot run on workflow_dispatch.
R2 every such publish job has `environment: npm`.
R3 every `tags:` trigger is exactly npm-v*.
R4 the tag/version check exists (it reads wasm/js/package.json and compares it with the tag).
R5 a manual run runs `npm publish --dry-run` in a step whose condition names workflow_dispatch.
R6 npm is installed as an exact 11.x version, 11.5.1 or later (trusted publishing needs it).
R7 every `uses:` action is pinned by a 40-character commit sha.
R8 id-token: write appears only in a job that has `environment: npm`.
"""

from __future__ import annotations

import pathlib
import re
import sys

JOB = re.compile(r"^  ([A-Za-z][A-Za-z0-9_-]*):\s*$")
JOB_IF = re.compile(r"^    if:\s*(.*)$")
ENVIRONMENT = re.compile(
    r"^    environment:\s*npm\s*$|^    environment:\s*\n      name:\s*npm\s*$",
    re.MULTILINE,
)
PUBLISH = re.compile(r"\bnpm publish\b")
DRY_RUN = "npm publish --dry-run"
TAG_VALUE = re.compile(r"""['"]([^'"]+)['"]""")
NPM_INSTALL = re.compile(r"npm install -g npm@(\S+)")
NPM_VERSION = re.compile(r"11\.(\d+)\.(\d+)")
NPM_MINIMUM = (5, 1)
USES = re.compile(r"^\s*-?\s*uses:\s*([^\s#]+)")
SHA = re.compile(r"[0-9a-f]{40}")
TAG_CONDITION = "github.ref_type == 'tag'"
TAG_PREFIX = "startsWith(github.ref_name, 'npm-v')"
WINDOW = 6

Fault = tuple[int, str]


def index(lines: list[str]) -> tuple[dict[int, str | None], dict[str, str], dict[str, str]]:
    """Return the job of each line, the job-level if of each job and the text of each job."""
    owner: dict[int, str | None] = {}
    rows: dict[str, list[str]] = {}
    conditions: dict[str, str] = {}
    current: str | None = None
    in_jobs = False
    for number, line in enumerate(lines, start=1):
        if line.startswith("jobs:"):
            in_jobs = True
            current = None
        elif line and not line[0].isspace():
            in_jobs = False
            current = None
        elif in_jobs and JOB.match(line):
            current = JOB.match(line).group(1)  # type: ignore[union-attr]
        owner[number] = current
        if current is None:
            continue
        rows.setdefault(current, []).append(line)
        match = JOB_IF.match(line)
        if match:
            conditions.setdefault(current, match.group(1))
    texts = {name: "\n".join(row) for name, row in rows.items()}
    return owner, conditions, texts


def publish_faults(lines: list[str], owner: dict[int, str | None],
                   conditions: dict[str, str], texts: dict[str, str]) -> list[Fault]:
    """R1 and R2: a publish without --dry-run is gated by tag and environment npm."""
    faults: list[Fault] = []
    for number, line in enumerate(lines, start=1):
        code = line.split("#", 1)[0]
        if not PUBLISH.search(code) or DRY_RUN in code:
            continue
        name = owner[number]
        condition = conditions.get(name or "", "")
        if TAG_CONDITION not in condition or TAG_PREFIX not in condition:
            message = (
                "R1 npm publish without --dry-run can run on "
                f"workflow_dispatch (job {name}): the job must require a tag npm-v*"
            )
            faults.append((number, message))
        if not ENVIRONMENT.search(texts.get(name or "", "")):
            faults.append((number, f"R2 npm publish has no environment: npm (job {name})"))
    return faults


def tag_faults(lines: list[str]) -> list[Fault]:
    """R3: every tags trigger is exactly npm-v*."""
    faults: list[Fault] = []
    for number, line in enumerate(lines, start=1):
        if re.match(r"^\s*tags:", line):
            values = TAG_VALUE.findall(line.split(":", 1)[1])
            if values != ["npm-v*"]:
                faults.append((number, f"R3 tag pattern is not npm-v*: {values}"))
    return faults


def dispatch_faults(lines: list[str]) -> list[Fault]:
    """R5: the dry run is limited to workflow_dispatch and is present."""
    faults: list[Fault] = []
    found = False
    for number, line in enumerate(lines, start=1):
        if DRY_RUN not in line:
            continue
        found = True
        if not any("workflow_dispatch" in row for row in lines[max(0, number - WINDOW):number]):
            message = "R5 the npm publish dry run is not limited to workflow_dispatch"
            faults.append((number, message))
    if not found:
        faults.append((1, "R5 the manual run has no npm publish --dry-run"))
    return faults


def token_faults(lines: list[str], owner: dict[int, str | None],
                 texts: dict[str, str]) -> list[Fault]:
    """R8: id-token: write appears only in a job with environment npm."""
    faults: list[Fault] = []
    for number, line in enumerate(lines, start=1):
        name = owner[number]
        if "id-token: write" in line and name is not None and not ENVIRONMENT.search(
            texts.get(name, "")
        ):
            faults.append((number, f"R8 id-token: write outside the publish job (job {name})"))
    return faults


def npm_faults(lines: list[str]) -> list[Fault]:
    """R6: npm is installed as an exact 11.x version, 11.5.1 or later."""
    faults: list[Fault] = []
    pins = 0
    for number, line in enumerate(lines, start=1):
        match = NPM_INSTALL.search(line.split("#", 1)[0])
        if not match:
            continue
        pins += 1
        version = NPM_VERSION.fullmatch(match.group(1))
        if not version or (int(version.group(1)), int(version.group(2))) < NPM_MINIMUM:
            message = "R6 npm must be an exact 11.x version, 11.5.1 or later: " + match.group(1)
            faults.append((number, message))
    if pins == 0:
        faults.append((1, "R6 npm install pin is missing"))
    return faults


def pin_faults(lines: list[str]) -> list[Fault]:
    """R7: every uses line names a 40-character commit sha."""
    faults: list[Fault] = []
    for number, line in enumerate(lines, start=1):
        match = USES.match(line)
        if not match:
            continue
        target = match.group(1).strip("'\"")
        if target.startswith("./") or "@" not in target:
            continue
        if not SHA.fullmatch(target.rsplit("@", 1)[1]):
            faults.append((number, f"R7 action is not pinned by a 40-character sha: {target}"))
    return faults


def shape_faults(text: str) -> list[Fault]:
    """R4 and the trigger rule: both triggers exist and the tag/version check is present."""
    faults: list[Fault] = []
    if not re.search(r"^  push:", text, re.MULTILINE):
        faults.append((1, "push trigger is missing"))
    if not re.search(r"^  workflow_dispatch:", text, re.MULTILINE):
        faults.append((1, "workflow_dispatch trigger is missing"))
    if "package.json" not in text or "github.ref_name" not in text or "npm-v" not in text:
        faults.append((1, "R4 tag/version check is missing"))
    return faults


def faults_of(text: str) -> list[Fault]:
    """Return a list of (line number, message) for every rule the text breaks."""
    lines = text.splitlines()
    owner, conditions, texts = index(lines)
    faults = publish_faults(lines, owner, conditions, texts)
    faults += tag_faults(lines)
    faults += dispatch_faults(lines)
    faults += token_faults(lines, owner, texts)
    faults += npm_faults(lines)
    faults += pin_faults(lines)
    faults += shape_faults(text)
    return sorted(faults)


GOOD_HEAD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm install -g npm@11.5.1
"""
TAG_CHECK = """      - name: Check that the tag is npm-v plus the package.json version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$TAG" != "npm-v${version}" ]; then
            echo "::error::tag $TAG must be npm-v${version}"
            exit 1
          fi
"""
DRY_RUN_STEP = """      - name: Manual run is a dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
"""
PUBLISH_JOB = """  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm install -g npm@11.5.1
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""
GOOD = GOOD_HEAD + TAG_CHECK + DRY_RUN_STEP + PUBLISH_JOB
JOB_GATE = "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"
PIN = "11bd71901bbe5b1630ceea73d27597364c9af683"


def publish_line(text: str) -> int:
    """Return the line number of the real publish command in text."""
    for number, line in enumerate(text.splitlines(), start=1):
        if "npm publish --provenance" in line:
            return number
    return 0


def self_test() -> int:
    """Check one good file and one bad file per failure; return 0 when all cases behave."""
    cases = [
        ("good file", GOOD, None, False),
        ("publish on dispatch", GOOD.replace(JOB_GATE, ""), "workflow_dispatch", True),
        ("publish without environment", GOOD.replace("    environment: npm\n", ""),
         "environment: npm", True),
        ("tag pattern", GOOD.replace("tags: ['npm-v*']", "tags: ['v*']", 1),
         "tag pattern", False),
        ("tag check missing", GOOD.replace(TAG_CHECK, ""), "tag/version check", False),
        ("action not pinned", GOOD.replace(PIN, "v4"), "40-character sha", False),
    ]
    status = 0
    for label, text, token, at_publish in cases:
        faults = faults_of(text)
        if token is None:
            ok = not faults
        else:
            line = publish_line(text) if at_publish else 0
            ok = any(token in message and (not at_publish or number == line)
                     for number, message in faults)
        if not ok:
            sys.stderr.write(f"check_npm_workflow: self-test failed: {label}: {faults}\n")
            status = 1
    if status == 0:
        sys.stdout.write("check_npm_workflow: self-test ok\n")
    return status


def main(argv: list[str]) -> int:
    """Check the workflow file named on the command line, or run the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        sys.stderr.write("usage: check_npm_workflow.py <npm.yml> | --self-test\n")
        return 2
    path = pathlib.Path(argv[0])
    faults = faults_of(path.read_text(encoding="utf-8"))
    for number, message in faults:
        sys.stderr.write(f"check_npm_workflow: {path}:{number}: {message}\n")
    if faults:
        return 1
    sys.stdout.write("npm workflow: ok\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
