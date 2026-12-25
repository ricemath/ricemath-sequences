#!/usr/bin/env python3
"""Check the text that a user reads for words of the work on the library.

Fails, with file and line, on:
  - `plan row` or `plan rows` (any case);
  - a task name: `SEQ-` followed by three or more words in capitals joined by `-`;
  - `Row ` or `task ` before a word that starts with `SEQ-`.

Checked: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/ (Markdown; fenced code blocks skipped), the citation fields of spec/
(source, via, read, locator, note) and the doc comments of src/ (lines `//!` and `///`).

Not checked: cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/, docs/sources/
(real COBOL names such as RM-...-OK live there), and the key `row:` of a spec file (no page
shows it).

Work notes in docs/ that no page links to are listed in WORK_NOTES with a reason.

Usage: python3 -I tools/check_user_text.py [--self-test]
Standard library only.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Work notes under docs/ that no page links to. Each entry: relative path and the reason.
WORK_NOTES = {}  # none: every checked page passes; no unlinked work note needs a skip

PLAN_ROW = re.compile(r"plan\s+rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bSEQ-(?:[A-Z0-9]+-){2}[A-Z0-9]+")
ROW_OR_TASK = re.compile(r"\b(?:Row|task)\s+`?SEQ-")

SPEC_CITATION = re.compile(r"^\s*-?\s*(source|via|read|locator|note):")
DOC_COMMENT = re.compile(r"^\s*(//!|///)")
FENCE = re.compile(r"^\s*(```|~~~)")


def findings_for_line(text):
    """Return a list of (kind, column) for one line of user text."""
    out = []
    if PLAN_ROW.search(text):
        out.append("plan row")
    if TASK_NAME.search(text):
        out.append("task name")
    if ROW_OR_TASK.search(text):
        out.append("Row or task before a task name")
    return out


def scan_lines(rel, lines, select):
    """select(i, line) -> True when line i is user text to check."""
    problems = []
    in_fence = False
    for i, line in enumerate(lines, start=1):
        if rel.endswith(".md"):
            if FENCE.match(line):
                in_fence = not in_fence
                continue
            if in_fence:
                continue
        if not select(line):
            continue
        for kind in findings_for_line(line):
            problems.append(f"{rel}:{i}: {kind}: {line.strip()}")
    return problems


def markdown_files():
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += sorted(ROOT.glob("*/README.md"))
    files += sorted((ROOT / "docs").glob("*.md"))
    for sub in ("docs/pages", "docs/guide", "docs/validation"):
        files += sorted((ROOT / sub).rglob("*.md"))
    skip = {ROOT / p for p in WORK_NOTES}
    return [f for f in files if f.is_file() and f not in skip]


def scan_repo():
    problems = []
    for path in markdown_files():
        rel = path.relative_to(ROOT).as_posix()
        lines = path.read_text(encoding="utf-8").splitlines()
        problems += scan_lines(rel, lines, lambda _: True)
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        rel = path.relative_to(ROOT).as_posix()
        lines = path.read_text(encoding="utf-8").splitlines()
        problems += scan_lines(rel, lines, lambda l: bool(SPEC_CITATION.match(l)))
    for path in sorted((ROOT / "src").rglob("*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        lines = path.read_text(encoding="utf-8").splitlines()
        problems += scan_lines(rel, lines, lambda l: bool(DOC_COMMENT.match(l)))
    return problems


def self_test():
    bad = [
        ("README.md", "The rule is in the plan row OF X."),
        ("README.md", "See plan rows for details."),
        ("spec/x.yaml", '    via: "SEQ-PAGES-SAY-WHAT-A-USER-CAN-DO-TODAY"'),
        ("src/x.rs", "//! Row `SEQ-NAMED-NUMBERS`"),
        ("src/x.rs", "//! task SEQ-A-B-C"),
    ]
    good = [
        ("tools/cobol.md", "The name RM-ADD-OK is a COBOL name."),
        ("README.md", "The plan is in PLAN.md."),
    ]
    failures = []
    for rel, text in bad:
        if not findings_for_line(text):
            failures.append(f"expected failure for {rel}: {text}")
    for rel, text in good:
        if findings_for_line(text):
            failures.append(f"expected pass for {rel}: {text}")
    # a fenced block must be skipped; a spec row key must not be scanned
    if scan_lines("spec/x.yaml", ["row: SEQ-NAMED-NUMBERS-AND-PRIME-COUNT-RS"], lambda l: bool(SPEC_CITATION.match(l))):
        failures.append("spec row key was scanned")
    fenced = ["```", "plan row", "```"]
    if scan_lines("README.md", fenced, lambda _: True):
        failures.append("fenced block was not skipped")
    return failures


def main(argv):
    if "--self-test" in argv:
        failures = self_test()
        for f in failures:
            print(f"check_user_text: self-test: {f}", file=sys.stderr)
        if failures:
            return 1
        print("check_user_text: self-test passed")
        return 0
    problems = scan_repo()
    for p in problems:
        print(f"check_user_text: {p}", file=sys.stderr)
    if problems:
        return 1
    print("check_user_text: user text is plain")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
