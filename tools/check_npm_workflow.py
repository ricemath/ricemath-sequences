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
ENVIRONMENT = re.compile(r"^    environment:\s*npm\s*$|^    environment:\s*\n      name:\s*npm\s*$", re.MULTILINE)
PUBLISH = re.compile(r"\bnpm publish\b")
DRY_RUN = "npm publish --dry-run"
TAG_VALUE = re.compile(r"""['"]([^'"]+)['"]""")
NPM_INSTALL = re.compile(r"npm install -g npm@(\S+)")
NPM_VERSION = re.compile(r"11\.(\d+)\.(\d+)")
USES = re.compile(r"^\s*-?\s*uses:\s*([^\s#]+)")
SHA = re.compile(r"[0-9a-f]{40}")
TAG_CONDITION = "github.ref_type == 'tag'"
TAG_PREFIX = "startsWith(github.ref_name, 'npm-v')"


def owners(lines):
    """Map each 1-based line number to the job that holds it, or None outside jobs."""
    owner = {}
    current = None
    in_jobs = False
    for number, line in enumerate(lines, start=1):
        if line.startswith("jobs:"):
            in_jobs = True
            current = None
        elif line and not line[0].isspace():
            in_jobs = False
            current = None
        elif in_jobs:
            match = JOB.match(line)
            if match:
                current = match.group(1)
        owner[number] = current
    return owner


def faults_of(text):
    """Return a list of (line number, message) for every rule the text breaks."""
    lines = text.splitlines()
    owner = owners(lines)
    job_lines = {}
    job_if = {}
    for number, line in enumerate(lines, start=1):
        name = owner[number]
        if name is None:
            continue
        job_lines.setdefault(name, []).append(line)
        match = JOB_IF.match(line)
        if match:
            job_if.setdefault(name, match.group(1))
    job_text = {name: "\n".join(rows) for name, rows in job_lines.items()}
    faults = []
    npm_pins = 0
    for number, line in enumerate(lines, start=1):
        code = line.split("#", 1)[0]
        name = owner[number]
        if "tags:" in code and re.match(r"^\s*tags:", code):
            values = TAG_VALUE.findall(code.split(":", 1)[1])
            if values != ["npm-v*"]:
                faults.append((number, f"R3 tag pattern is not npm-v*: {values}"))
        if PUBLISH.search(code) and DRY_RUN not in code:
            condition = job_if.get(name, "")
            if TAG_CONDITION not in condition or TAG_PREFIX not in condition:
                faults.append((number, f"R1 npm publish without --dry-run can run on workflow_dispatch "
                                       f"(job {name}): the job must require a tag npm-v*"))
            if not ENVIRONMENT.search(job_text.get(name, "")):
                faults.append((number, f"R2 npm publish has no environment: npm (job {name})"))
        if DRY_RUN in code:
            window = lines[max(0, number - 6):number]
            if not any("workflow_dispatch" in row for row in window):
                faults.append((number, "R5 the npm publish dry run is not limited to workflow_dispatch"))
        if "id-token: write" in code and name is not None:
            if not ENVIRONMENT.search(job_text.get(name, "")):
                faults.append((number, f"R8 id-token: write outside the publish job (job {name})"))
        match = NPM_INSTALL.search(code)
        if match:
            npm_pins += 1
            version = NPM_VERSION.fullmatch(match.group(1))
            if not version or (int(version.group(1)), int(version.group(2))) < (5, 1):
                faults.append((number, f"R6 npm must be an exact 11.x version, 11.5.1 or later: "
                                       f"{match.group(1)}"))
        match = USES.match(line)
        if match:
            target = match.group(1).strip("'\"")
            if not target.startswith("./") and "@" in target:
                ref = target.rsplit("@", 1)[1]
                if not SHA.fullmatch(ref):
                    faults.append((number, f"R7 action is not pinned by a 40-character sha: {target}"))
    whole = "\n".join(lines)
    if not re.search(r"^  push:", whole, re.MULTILINE) or not re.search(r"^  workflow_dispatch:", whole, re.MULTILINE):
        faults.append((1, "push and workflow_dispatch triggers are both required"))
    if not any(re.match(r"^\s*tags:", row) for row in lines):
        faults.append((1, "R3 the push tag trigger is missing"))
    if "package.json" not in whole or "github.ref_name" not in whole or "npm-v" not in whole:
        faults.append((1, "R4 tag/version check is missing"))
    if npm_pins == 0:
        faults.append((1, "R6 npm install pin is missing"))
    if not any(DRY_RUN in row for row in lines):
        faults.append((1, "R5 the manual run has no npm publish --dry-run"))
    return faults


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


def self_test():
    """Check one good file and one bad file per rule; return 0 when all cases behave."""
    cases = [
        ("good file", GOOD, None),
        ("publish on dispatch", GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
         "workflow_dispatch"),
        ("publish without environment", GOOD.replace("    environment: npm\n", ""), "environment: npm"),
        ("tag pattern", GOOD.replace("tags: ['npm-v*']", "tags: ['v*']", 1), "tag pattern"),
        ("tag check missing", GOOD.replace(TAG_CHECK, ""), "tag/version check"),
        ("action not pinned", GOOD.replace("11bd71901bbe5b1630ceea73d27597364c9af683", "v4"), "40-character sha"),
    ]
    status = 0
    for label, text, expected in cases:
        faults = faults_of(text)
        if expected is None:
            ok = not faults
        else:
            publish_line = next((n for n, row in enumerate(text.splitlines(), 1)
                                 if "npm publish" in row and "--dry-run" not in row), None)
            ok = any(expected in message for _, message in faults)
            if label == "publish on dispatch" or label == "publish without environment":
                ok = ok and any(number == publish_line for number, _ in faults)
        if not ok:
            print(f"check_npm_workflow: self-test failed: {label}: {faults}", file=sys.stderr)
            status = 1
    if status == 0:
        print("check_npm_workflow: self-test ok")
    return status


def main(argv):
    """Check the workflow file named on the command line, or run the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py <npm.yml> | --self-test", file=sys.stderr)
        return 2
    path = pathlib.Path(argv[0])
    faults = faults_of(path.read_text(encoding="utf-8"))
    for number, message in faults:
        print(f"check_npm_workflow: {path}:{number}: {message}", file=sys.stderr)
    if faults:
        return 1
    print("npm workflow: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
