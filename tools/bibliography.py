"""Register of sources and methods (standard library only).

`python3 -I tools/bibliography.py --check` checks the register; `--write` writes the files that
follow from it (docs/bibliography/works.bib and docs/pages/bibliography.md). Read
docs/bibliography/README.md for the form of the register. Options: `--root DIR` (default: the
repository) and `--modules a,b` (default: the modules of the register) let a test use a
small sample.
"""

from __future__ import annotations

import pathlib
import re
import sys
import tomllib

HERE = pathlib.Path(__file__).resolve().parent.parent
MODULES = ["fibonacci", "combinatorial", "elementary", "partitions", "primes", "arithmetic",
           "transform", "euler_transform", "berlekamp_massey", "linear_recurrence", "guess"]
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
OWN = {"definition", "derived"}
READS = {"direct", "via", "none"}
RANK = {"none": 0, "via": 1, "direct": 2}
BIB = {"paper": "article", "book": "book", "report": "techreport"}
READ_TEXT = {
    "direct": "read directly by the authors",
    "via": "known only through another work that was read",
    "none": "not read; the register holds the publication data only",
}


def slug(heading: str) -> str:
    """Return the anchor of a heading (lower case, spaces to hyphens, no punctuation)."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def load(root: pathlib.Path, name: str) -> dict:
    """Return a TOML file of docs/bibliography, or an empty table when it is absent."""
    path = root / "docs" / "bibliography" / name
    if not path.exists():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8"))


def names_file(path: pathlib.Path) -> dict[str, str]:
    """Return the first column of a text file as keys and the second as the reason."""
    out: dict[str, str] = {}
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                name, _, reason = line.partition("\t")
                out[name.strip()] = reason.strip()
    return out


def public_functions(root: pathlib.Path, modules: list[str]) -> dict[str, str]:
    """Return each top-level public function of the modules, with its module."""
    found: dict[str, str] = {}
    for module in modules:
        path = root / "src" / f"{module}.rs"
        if not path.exists():
            continue
        text = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
        for name in re.findall(r"^pub (?:const )?fn (\w+)", text, re.MULTILINE):
            found[name] = module
    return found


def headings(root: pathlib.Path, method: str) -> bool:
    """Return True when `docs/methods/<module>.md#<anchor>` names an existing heading."""
    file, _, anchor = method.partition("#")
    path = root / file
    if not file.startswith("docs/methods/") or not path.exists():
        return False
    for line in path.read_text(encoding="utf-8").splitlines():
        match = re.match(r"#+\s+(.*)", line)
        if match and slug(match.group(1)) == anchor:
            return True
    return False


def complete(name: str, funcs: dict, works: dict, root: pathlib.Path, seen: tuple = ()) -> bool:
    """Return True when the function is complete by the rules of the register."""
    entry = funcs.get(name)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return complete(entry.get("of", ""), funcs, works, root, (*seen, name))
    if kind in OWN:
        return headings(root, entry.get("method", ""))
    for ref in entry.get("refs", []):
        good = ref.get("read") in ("direct", "via") and ref.get("locator", "missing") != "missing"
        if good and ref.get("work") in works:
            return True
    return False


def work_reads(funcs: dict) -> dict[str, str]:
    """Return the highest read state that the register gives to each work."""
    state: dict[str, str] = {}
    for entry in funcs.values():
        for ref in entry.get("refs", []):
            key, read = ref.get("work", ""), ref.get("read", "none")
            if RANK.get(read, 0) >= RANK[state.get(key, "none")]:
                state[key] = read
    return state


def spec_faults(root: pathlib.Path, modules: list[str], works: dict, funcs: dict) -> list[str]:
    """Return the faults of the `work:` lines of the specs."""
    errors, state = [], work_reads(funcs)
    for module in modules:
        path = root / "spec" / f"{module}.yaml"
        if not path.exists():
            continue
        text = path.read_text(encoding="utf-8")
        for block in re.split(r"^  - source:", text, flags=re.MULTILINE)[1:]:
            key = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
            read = re.search(r"^\s+read:\s*(\S+)", block, re.MULTILINE)
            if not key:
                continue
            if key.group(1) not in works:
                errors.append(f"spec/{module}.yaml: work {key.group(1)} is not in works.toml")
            elif read and RANK.get(read.group(1), 0) > RANK[state.get(key.group(1), "none")]:
                errors.append(f"spec/{module}.yaml: read {read.group(1)} for {key.group(1)} says "
                              f"more than the register ({state.get(key.group(1), 'none')})")
    return errors


def render_bib(works: dict) -> str:
    """Return the text of works.bib."""
    out = []
    for key in sorted(works):
        w = works[key]
        fields = [("author", " and ".join(w.get("authors", []))), ("title", w.get("title", "")),
                  ("year", str(w.get("year", ""))), ("journal" if w.get("kind") == "paper"
                                                      else "howpublished", w.get("container", "")),
                  ("volume", str(w.get("volume", ""))), ("number", str(w.get("issue", ""))),
                  ("pages", w.get("pages", "")), ("publisher", w.get("publisher", "")),
                  ("edition", w.get("edition", "")), ("doi", w.get("doi", "")),
                  ("url", w.get("url", ""))]
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields if v)
        out.append(f"@{BIB.get(w.get('kind'), 'misc')}{{{key},\n{body}\n}}\n")
    return "\n".join(out)


def render_page(root: pathlib.Path, works: dict, funcs: dict) -> str:
    """Return the text of docs/pages/bibliography.md."""
    page = root / "docs" / "pages" / "functions.md"
    head, foot = "", ""
    if page.exists():
        text = page.read_text(encoding="utf-8")
        lang = re.search(r"^\*\*Languages:\*\*.*$", text, re.MULTILINE)
        head = (lang.group(0) + "\n\n") if lang else ""
        cut = text.rfind("---\n**[justanyone.com]")
        foot = ("\n" + text[cut:]) if cut >= 0 else ""
    state = work_reads(funcs)
    intro = ("Each work below is named by the register of this library. The read state says what "
             "the authors did: a publication can be named in the register and still be unread. "
             "A function "
             "with no read source stays on the list of open gaps until a source is read or a full "
             "derivation is written.\n")
    out = [head + "# Sources of the functions\n", intro]
    for key in sorted(works):
        w = works[key]
        place = ", ".join(str(w[k]) for k in ("container", "volume", "pages") if k in w)
        used = sorted(n for n, e in funcs.items()
                      if any(r.get("work") == key for r in e.get("refs", [])))
        out.extend((f"## {key}\n",
                    (f"{', '.join(w.get('authors', []))} ({w.get('year', '')}), "
                     f"{w.get('title', '')}. {place}.")))
        if w.get("doi"):
            out.append(f"\nDOI: {w['doi']}")
        out.extend((f"\nPublication data checked: {w.get('checked', 'no')}.",
                    f"\nRead state: {READ_TEXT[state.get(key, 'none')]}."))
        out.append("\nFunctions: " + (", ".join(f"`{n}`" for n in used) or "none") + ".\n")
    return "\n".join(out) + foot


def entry_faults(name: str, entry: dict, works: dict, funcs: dict, root: pathlib.Path) -> list[str]:
    """Return the faults of one register entry."""
    errors = []
    kind = entry.get("kind")
    if kind not in KINDS:
        errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as" and entry.get("of") not in funcs:
        errors.append(f"{name}: same-as names no entry in `of`")
    if kind != "same-as" and not headings(root, entry.get("method", "")):
        errors.append(f"{name}: method heading missing; write the section named by `method`")
    for ref in entry.get("refs", []):
        errors += ref_faults(name, ref, works)
    return errors


def ref_faults(name: str, ref: dict, works: dict) -> list[str]:
    """Return the faults of one ref."""
    errors = []
    if ref.get("work") not in works:
        errors.append(f"{name}: ref names no work: {ref.get('work')}")
    if ref.get("read") not in READS:
        errors.append(f"{name}: ref read must be direct, via or none")
    if ref.get("read") == "via" and ref.get("via") not in works:
        errors.append(f"{name}: read via needs `via` = the key of the work that was read")
    if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
        errors.append(f"{name}: a direct or via ref needs a locator; write it from the work")
    return errors


def gap_faults(public: dict, funcs: dict, lists: tuple[dict, dict], works: dict,
               root: pathlib.Path) -> list[str]:
    """Return the faults of the gap list and of the completeness of each entry."""
    gaps, first = lists
    errors = []
    for name in sorted(funcs):
        done = complete(name, funcs, works, root)
        if done and name in gaps:
            errors.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
        if not done and name not in gaps:
            errors.append(f"{name}: not complete; add `{name}<TAB>reason` "
                          f"to docs/missing-citations.txt")
    for name in sorted(gaps):
        if name not in first:
            errors.append(f"{name}: in the gap list but not in docs/bibliography/first-gaps.txt "
                          f"(the list only gets shorter)")
        if name not in public and name not in funcs:
            errors.append(f"{name}: gap name does not exist in src/")
    return errors


def check(root: pathlib.Path, modules: list[str]) -> list[str]:
    """Return every fault of the register."""
    works = load(root, "works.toml")
    funcs = load(root, "functions.toml")
    gaps = names_file(root / "docs" / "missing-citations.txt")
    first = names_file(root / "docs" / "bibliography" / "first-gaps.txt")
    public = public_functions(root, modules)
    errors = [f'{name}: no entry; add ["{name}"] to docs/bibliography/functions.toml '
              f"(src/{module}.rs)"
              for name, module in sorted(public.items()) if name not in funcs and name not in gaps]
    for name, entry in sorted(funcs.items()):
        if name.split("::")[-1] not in ("*", *public):
            errors.append(f"{name}: no such function in src/")
        errors += entry_faults(name, entry, works, funcs, root)
    errors += gap_faults(public, funcs, (gaps, first), works, root)
    errors += spec_faults(root, modules, works, funcs)
    for rel, text in written(root, works, funcs).items():
        path = root / rel
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            errors.append(f"{rel}: differs from what --write gives; "
                          f"run tools/bibliography.py --write")
    return errors


def written(root: pathlib.Path, works: dict, funcs: dict) -> dict[str, str]:
    """Return the generated files, by path."""
    return {"docs/bibliography/works.bib": render_bib(works),
            "docs/pages/bibliography.md": render_page(root, works, funcs)}


def main(argv: list[str]) -> int:
    """Run the command; return the exit code."""
    root, modules, mode = HERE, MODULES, ""
    args = argv.copy()
    while args:
        arg = args.pop(0)
        if arg == "--root" and args:
            root = pathlib.Path(args.pop(0))
        elif arg == "--modules" and args:
            modules = [m for m in args.pop(0).split(",") if m]
        elif arg in ("--check", "--write"):
            mode = arg
        else:
            print("usage: bibliography.py [--root DIR] [--modules a,b] --check|--write")
            return 2
    if mode == "--write":
        files = written(root, load(root, "works.toml"), load(root, "functions.toml"))
        for rel, text in files.items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text, encoding="utf-8")
        return 0
    if mode == "--check":
        errors = check(root, modules)
        for line in errors:
            print(f"bibliography: {line}")
        return 1 if errors else 0
    print("usage: bibliography.py [--root DIR] [--modules a,b] --check|--write")
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
