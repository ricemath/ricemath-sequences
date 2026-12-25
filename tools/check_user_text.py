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
from collections.abc import Iterator

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Work notes under docs/ that no page links to. Each entry: relative path and the reason.
WORK_NOTES: dict[str, str] = {}  # none: every checked page passes; no skip is needed

PLAN_ROW = re.compile(r"plan\s+rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bSEQ-(?:[A-Z0-9]+-){2}[A-Z0-9]+")
ROW_OR_TASK = re.compile(r"\b(?:Row|task)\s+`?SEQ-")

SPEC_CITATION = re.compile(r"^\s*-?\s*(source|via|read|locator|note):")
DOC_COMMENT = re.compile(r"^\s*(//!|///)")
FENCE = re.compile(r"^\s*(```|~~~)")


def findings_for_line(text: str) -> list[str]:
    """Return the kinds of finding in one line of user text."""
    checks = [
        (PLAN_ROW, "plan row"),
        (TASK_NAME, "task name"),
        (ROW_OR_TASK, "Row or task before a task name"),
    ]
    return [kind for pattern, kind in checks if pattern.search(text)]


def checked_lines(
    rel: str, lines: list[str], wanted: re.Pattern[str] | None
) -> Iterator[tuple[int, str]]:
    """Yield (line number, line) for each line of one file that is user text."""
    in_fence = False
    for number, line in enumerate(lines, start=1):
        if rel.endswith(".md"):
            if FENCE.match(line):
                in_fence = not in_fence
                continue
            if in_fence:
                continue
        if wanted is None or wanted.match(line):
            yield number, line


def user_lines(rel: str, lines: list[str], wanted: re.Pattern[str] | None) -> list[str]:
    """Return the findings of one file, as `file:line: kind: text`."""
    return [
        f"{rel}:{number}: {kind}: {line.strip()}"
        for number, line in checked_lines(rel, lines, wanted)
        for kind in findings_for_line(line)
    ]


def markdown_files() -> list[pathlib.Path]:
    """Return the Markdown files that a user reads."""
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += sorted(ROOT.glob("*/README.md"))
    files += sorted((ROOT / "docs").glob("*.md"))
    files += [f for sub in ("docs/pages", "docs/guide", "docs/validation")
              for f in sorted((ROOT / sub).rglob("*.md"))]
    skip = {ROOT / p for p in WORK_NOTES}
    return [f for f in files if f.is_file() and f not in skip]


def read_lines(path: pathlib.Path) -> list[str]:
    """Return the lines of a text file."""
    return path.read_text(encoding="utf-8").splitlines()


def scan_repo() -> list[str]:
    """Return every finding in the checked user text of the repository."""
    groups = [
        (markdown_files(), None),
        (sorted((ROOT / "spec").glob("*.yaml")), SPEC_CITATION),
        (sorted((ROOT / "src").rglob("*.rs")), DOC_COMMENT),
    ]
    return [
        problem
        for paths, wanted in groups
        for path in paths
        for problem in user_lines(path.relative_to(ROOT).as_posix(), read_lines(path), wanted)
    ]


def self_test() -> list[str]:
    """Return the failures of the self-test; an empty list means it passed."""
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
    failures: list[str] = []
    for rel, text in bad:
        if not findings_for_line(text):
            failures.append(f"expected failure for {rel}: {text}")
    for rel, text in good:
        if findings_for_line(text):
            failures.append(f"expected pass for {rel}: {text}")
    # a spec row key must not be scanned
    row_key = ["row: SEQ-NAMED-NUMBERS-AND-PRIME-COUNT-RS"]
    if user_lines("spec/x.yaml", row_key, SPEC_CITATION):
        failures.append("spec row key was scanned")
    # a fenced block must be skipped
    if user_lines("README.md", ["```", "plan row", "```"], None):
        failures.append("fenced block was not skipped")
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test or the repository check; return the exit code."""
    if "--self-test" in argv:
        failures = self_test()
        for failure in failures:
            print(f"check_user_text: self-test: {failure}", file=sys.stderr)
        if failures:
            return 1
        print("check_user_text: self-test passed")
        return 0
    problems = scan_repo()
    for problem in problems:
        print(f"check_user_text: {problem}", file=sys.stderr)
    if problems:
        return 1
    print("check_user_text: user text is plain")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
