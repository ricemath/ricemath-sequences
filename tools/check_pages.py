#!/usr/bin/env python3
"""Check the user pages of the repository. Standard library only. Use --self-test to test the checker."""
import re
import sys
from pathlib import Path

LANGUAGES = '**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#vb)'
FOOTER = '---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.\n\n<!-- user-page -->'
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
REFERENCE = ("functions.md", "under-construction.md")
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "docs/*.md", "docs/pages/*.md"]


def key(text):
    return re.sub(r"[^a-z0-9]", "", text.lower())


def crate_functions(lib_text):
    """The public function names re-exported at the crate root."""
    names = set()
    for body in re.findall(r"pub use \w+::(\{[^}]*\}|\w+);", lib_text):
        names.update(n for n in re.findall(r"\w+", body) if n[0].islower())
    return sorted(names)


def match(heading, funcs):
    """The function that a header names, or None. Go may add a New prefix."""
    found = re.search(r"[A-Za-z_][A-Za-z0-9_]*", heading.replace("`", ""))
    if not found:
        return None
    k = key(found.group(0))
    table = {key(f): f for f in funcs}
    if k in table:
        return table[k]
    return table.get(k[3:]) if k.startswith("new") else None


def plain_words(text, funcs):
    """Map each documented function to its In plain words paragraph ("" when missing)."""
    found, current = {}, None
    for line in text.splitlines():
        if line.startswith("#"):
            current = match(line.lstrip("#").strip(), funcs)
            if current:
                found.setdefault(current, "")
        elif current and line.startswith("**In plain words:**"):
            found[current] = line.strip()
    return found


def check_page(name, text, funcs, plain):
    """Return the list of faults of one page; empty when the page is good."""
    if MARK not in text:
        return []
    faults = []
    base = name.rsplit("/", 1)[-1]
    if base == "functions.md":
        got = plain_words(text, funcs)
        for f in funcs:
            if f not in got:
                faults.append("%s: no ### header for %s" % (name, f))
            elif not got[f]:
                faults.append("%s: no In plain words paragraph for %s" % (name, f))
        plain.update(got)
    if LANGUAGES not in text:
        faults.append("%s: the Languages line is missing or changed" % name)
    if FOOTER not in text:
        faults.append("%s: the footer is missing or changed" % name)
    if base not in REFERENCE and "## Release notes" not in text:
        faults.append("%s: the ## Release notes section is missing" % name)
    body = text.split("\n## Technical notes", 1)[0]
    faults += ["%s: banned text %r" % (name, b) for b in BANNED if b in body]
    if base not in REFERENCE:
        got = plain_words(text, funcs)
        skipped = {key(n) for m in re.findall(r"^Not in this language:(.*)$", text, re.M)
                   for n in re.findall(r"[A-Za-z0-9_]+", m)}
        for f in funcs:
            if f in got and plain.get(f) != got[f]:
                faults.append("%s: the In plain words paragraph of %s differs from functions.md" % (name, f))
            elif f not in got and key(f) not in skipped and not ({"new" + key(f)} & skipped):
                faults.append("%s: function %s is neither documented nor listed in Not in this language" % (name, f))
    return faults


def run(root):
    funcs = crate_functions((root / "src/lib.rs").read_text())
    ref = root / "docs/pages/functions.md"
    if not ref.is_file():
        return ["docs/pages/functions.md is missing"]
    plain = {}
    faults = check_page("docs/pages/functions.md", ref.read_text(), funcs, plain)
    if MARK not in ref.read_text():
        faults.append("docs/pages/functions.md: the user-page line is missing")
    seen = {ref}
    for pattern in PAGES:
        for path in sorted(root.glob(pattern)):
            if path not in seen and path.is_file():
                seen.add(path)
                faults += check_page(str(path.relative_to(root)), path.read_text(), funcs, plain)
    return faults


def self_test():
    funcs = ["rafter_length", "next_prime"]
    ref = "# x\n%s\n## G\n### `rafter_length`\n**In plain words:** Tells a length.\n### `next_prime`\n**In plain words:** Finds a prime.\n%s\n" % (LANGUAGES, FOOTER)
    page = "# p\n%s\n### RafterLength\n**In plain words:** Tells a length.\nNot in this language: nextPrime\n## Release notes\n%s\n" % (LANGUAGES, FOOTER)
    cases = [
        ("good reference", "functions.md", ref, 0),
        ("missing function section", "functions.md", ref.replace("### `next_prime`\n", ""), 1),
        ("missing plain words", "functions.md", ref.replace("**In plain words:** Finds a prime.\n", ""), 1),
        ("good page, Go prefix, skip line", "go/README.md", page.replace("RafterLength", "NewRafterLength"), 0),
        ("changed plain words", "p.md", page.replace("a length", "a size"), 1),
        ("missing footer", "p.md", page.replace(FOOTER, MARK), 1),
        ("missing languages line", "p.md", page.replace(LANGUAGES, ""), 1),
        ("missing release notes", "p.md", page.replace("## Release notes", "## Other"), 1),
        ("banned text", "p.md", page + "\nSee PLAN.md\n", 1),
        ("banned text in technical notes", "p.md", page + "\n## Technical notes\nSee PLAN.md\n", 0),
        ("function left out without a line", "p.md", page.replace("Not in this language: nextPrime\n", ""), 1),
        ("page without the mark", "p.md", "PLAN.md\n", 0),
    ]
    bad = 0
    for label, name, text, want in cases:
        plain = {}
        check_page("functions.md", ref, funcs, plain)
        got = check_page(name, text, funcs, plain)
        if bool(got) != bool(want):
            bad += 1
            print("self-test FAILED:", label, got)
    print("self-test: %d cases, %d failed" % (len(cases), bad))
    return bad == 0


def main():
    if "--self-test" in sys.argv:
        return 0 if self_test() else 1
    faults = run(Path(__file__).resolve().parent.parent)
    for fault in faults:
        print("check_pages:", fault)
    if not faults:
        print("check_pages: ok")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
