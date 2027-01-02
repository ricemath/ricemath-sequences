"""Check the user pages of the repository (standard library only).

Run `python3 -I tools/check_pages.py` for the check and `--self-test` to test the checker.
"""

from __future__ import annotations

import pathlib
import re
import sys

BASE = "https://github.com/ricemath/ricemath-sequences/blob/main/"
PREP = "<!-- package: in preparation -->"
LINK_TEXT = """Rust=README.md|Go=go/README.md|Python=python/README.md
JavaScript and TypeScript=wasm/js/README.md|C=docs/c-api.md|R=r/README.md
Perl=docs/perl.md|Java=java/README.md|Ada=docs/ada.md
Kotlin=kotlin/README.md|Fortran=fortran/README.md
MATLAB and Octave=docs/matlab.md|C# and .NET=csharp/README.md|Excel=docs/excel.md
PHP=php/README.md|Swift=swift/README.md
Visual Basic=vb/README.md|COBOL=cobol/README.md|Blood=blood/README.md"""
LINKS = [e.split("=") for e in LINK_TEXT.replace("\n", "|").split("|")]
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{label}]({BASE}{path})" for label, path in LINKS
)
MARK = "<!-- user-page -->"
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n" + MARK
)
BANNED_TEXT = (
    "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X"
    "|not yet published|names no overlap"
)
BANNED = re.split(r"[|]", BANNED_TEXT)
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
REFERENCE = ("functions.md", "under-construction.md", "bibliography.md")
PAGES = re.split(
    r"\s",
    "README.md r/README.md python/README.md wasm/js/README.md "
    "go/README.md csharp/README.md cobol/README.md fortran/README.md java/README.md "
    "kotlin/README.md php/README.md swift/README.md vb/README.md blood/README.md "
    "docs/*.md docs/pages/*.md",
)


def key(text: str) -> str:
    """Compare names without case and without punctuation."""
    return re.sub(r"[^a-z0-9]", "", text.lower())


def crate_functions(lib_text: str) -> list[str]:
    """Return the public function names re-exported at the crate root."""
    names: set[str] = set()
    for body in re.findall(r"pub use \w+::(\{[^}]*\}|\w+);", lib_text):
        names.update(n for n in re.findall(r"\w+", body) if n[0].islower())
    return sorted(names)


def match(heading: str, funcs: list[str]) -> str | None:
    """Return the function that a header names; Go may add a New prefix."""
    found = re.search(r"[A-Za-z_][A-Za-z0-9_]*", heading.replace("`", ""))
    if not found:
        return None
    name = key(found.group(0))
    table = {key(f): f for f in funcs}
    if name in table:
        return table[name]
    return table.get(name[3:]) if name.startswith("new") else None


def plain_words(text: str, funcs: list[str]) -> dict[str, str]:
    """Map each documented function to its In plain words line ("" when missing)."""
    found: dict[str, str] = {}
    current = None
    for line in text.splitlines():
        if line.startswith("#"):
            current = match(line.lstrip("#").strip(), funcs)
            if current:
                found.setdefault(current, "")
        elif current and line.startswith("**In plain words:**"):
            found[current] = line.strip()
    return found


def check_reference(name: str, text: str, funcs: list[str]) -> list[str]:
    """Check that functions.md has a header and plain words for each function."""
    got = plain_words(text, funcs)
    faults = [f"{name}: no ### header for {f}" for f in funcs if f not in got]
    faults += [
        f"{name}: no In plain words paragraph for {f}" for f in funcs if f in got and not got[f]
    ]
    return faults


def check_functions(name: str, text: str, funcs: list[str], plain: dict[str, str]) -> list[str]:
    """Check the functions that a language page documents against functions.md."""
    got = plain_words(text, funcs)
    lines = re.findall(r"^Not in this language:(.*)$", text, re.MULTILINE)
    skipped = {key(n) for line in lines for n in re.findall(r"[A-Za-z0-9_]+", line)}
    faults = []
    for f in funcs:
        if f in got and plain.get(f) != got[f]:
            faults.append(f"{name}: the plain words of {f} differ from functions.md")
        elif f not in got and not {key(f), "new" + key(f)} & skipped:
            faults.append(f"{name}: {f} is not documented and not in Not in this language")
    return faults


def check_page(name: str, text: str, funcs: list[str], plain: dict[str, str]) -> list[str]:
    """Return the faults of one page; empty when the page is good or has no user-page line."""
    if MARK not in text:
        return []
    base = name.rsplit("/", 1)[-1]
    faults = []
    if base == "functions.md":
        faults += check_reference(name, text, funcs)
        plain.update(plain_words(text, funcs))
    for ok, what in ((LANGUAGES in text, "the Languages line"), (FOOTER in text, "the footer")):
        if not ok:
            faults.append(f"{name}: {what} is missing or changed")
    if base not in REFERENCE:
        if "## Release notes" not in text:
            faults.append(f"{name}: the ## Release notes section is missing")
        if PREP not in text:
            faults += check_functions(name, text, funcs, plain)
    body = text.split("\n## Technical notes", 1)[0]
    faults += [f"{name}: banned text {b!r}" for b in BANNED if b in body]
    faults += [
        f"{name}: registry absence claim {match.group(0)!r}"
        for match in REGISTRY_ABSENCE.finditer(body)
    ]
    return faults


def run(root: pathlib.Path) -> list[str]:
    """Check functions.md and every page that has the user-page line."""
    funcs = crate_functions((root / "src/lib.rs").read_text(encoding="utf-8"))
    ref = root / "docs/pages/functions.md"
    if not ref.is_file():
        return ["docs/pages/functions.md is missing"]
    plain: dict[str, str] = {}
    text = ref.read_text(encoding="utf-8")
    faults = check_page("docs/pages/functions.md", text, funcs, plain)
    if MARK not in text:
        faults.append("docs/pages/functions.md: the user-page line is missing")
    for pattern in PAGES:
        for path in sorted(root.glob(pattern)):
            if path != ref and path.is_file():
                page = path.read_text(encoding="utf-8")
                faults += check_page(str(path.relative_to(root)), page, funcs, plain)
    return faults


def self_test() -> bool:
    """Run each fault case; return True when every case gives the expected answer."""
    funcs = ["rafter_length", "next_prime"]
    ref = (
        f"# x\n{LANGUAGES}\n## G\n### `rafter_length`\n**In plain words:** Tells a length.\n"
        f"### `next_prime`\n**In plain words:** Finds a prime.\n{FOOTER}\n"
    )
    page = (
        f"# p\n{LANGUAGES}\n### RafterLength\n**In plain words:** Tells a length.\n"
        f"Not in this language: nextPrime\n## Release notes\n{FOOTER}\n"
    )
    prep = f"# k\n{LANGUAGES}\n{PREP}\nIn preparation.\n## Release notes\n{FOOTER}\n"
    finds = "**In plain words:** Finds a prime.\n"
    cases = [
        ("good reference", "functions.md", ref, 0),
        ("missing function section", "functions.md", ref.replace("### `next_prime`\n", ""), 1),
        ("missing plain words", "functions.md", ref.replace(finds, ""), 1),
        ("Go prefix", "go/README.md", page.replace("RafterLength", "NewRafterLength"), 0),
        ("changed plain words", "p.md", page.replace("a length", "a size"), 1),
        ("missing footer", "p.md", page.replace(FOOTER, MARK), 1),
        ("missing languages line", "p.md", page.replace(LANGUAGES, ""), 1),
        ("missing release notes", "p.md", page.replace("## Release notes", "## Other"), 1),
        ("banned text", "p.md", page + "\nSee PLAN.md\n", 1),
        ("registry absence claim", "p.md", page + "\nThe package is not on NuGet yet.\n", 1),
        ("banned text in technical notes", "p.md", page + "\n## Technical notes\nPLAN.md\n", 0),
        ("function left out", "p.md", page.replace("Not in this language: nextPrime\n", ""), 1),
        ("package in preparation", "kotlin/README.md", prep, 0),
        ("language page without functions", "kotlin/README.md", prep.replace(PREP + "\n", ""), 1),
        ("page without the mark", "p.md", "PLAN.md\n", 0),
    ]
    bad = 0
    for label, name, text, want in cases:
        plain: dict[str, str] = {}
        check_page("functions.md", ref, funcs, plain)
        got = check_page(name, text, funcs, plain)
        if bool(got) != bool(want):
            bad += 1
            print("self-test FAILED:", label, got)
    print(f"self-test: {len(cases)} cases, {bad} failed")
    return bad == 0


def main() -> int:
    """Run the self-test or the check; return the exit code."""
    if "--self-test" in sys.argv:
        return 0 if self_test() else 1
    faults = run(pathlib.Path(__file__).resolve().parent.parent)
    for fault in faults:
        print("check_pages:", fault)
    if not faults:
        print("check_pages: ok")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
