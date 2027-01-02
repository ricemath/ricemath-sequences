"""Check the Blood user page against the code of blood/.

Use: python3 -I tools/blood/check_page.py names [ROOT]
     python3 -I tools/blood/check_page.py example OUTPUT_FILE [ROOT]
     python3 -I tools/blood/check_page.py --self-test

`names` fails for a public function of src/ that is neither in blood/sequences/ nor in the
line `Not in this language:` of blood/README.md. `example` fails when the program on the page
differs from blood/example/example.blood, or when the output on the page differs from the
output of the built program (in OUTPUT_FILE).
"""

import re
import sys
import tempfile
from pathlib import Path

ENDINGS = ("_ratio", "_i64", "_u", "_propagate")
SOURCE_MARK = "<!-- source of blood/example/example.blood -->"
OUTPUT_MARK = "<!-- expected output of blood/example/example.blood -->"


def rust_names(root: Path) -> set[str]:
    """Return the public function names of the public modules of src/."""
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    names: set[str] = set()
    for module in re.findall(r"^pub mod (\w+);", lib, re.MULTILINE):
        body = (root / "src" / f"{module}.rs").read_text(encoding="utf-8")
        body = body.split("#[cfg(test)]")[0]
        names.update(re.findall(r"^\s*pub fn (\w+)", body, re.MULTILINE))
    return names


def blood_names(root: Path) -> set[str]:
    """Return the public function names of blood/sequences/ (tests excluded)."""
    names: set[str] = set()
    for path in sorted((root / "blood/sequences").glob("*.blood")):
        if not path.stem.endswith("_tests"):
            names.update(
                re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
            )
    return names


def name_faults(root: Path) -> list[str]:
    """Return one fault for each name of src/ that is in neither the package nor the line."""
    page = (root / "blood/README.md").read_text(encoding="utf-8")
    line = " ".join(re.findall(r"^Not in this language:(.*)$", page, re.MULTILINE))
    words = set(re.findall(r"[A-Za-z0-9_]+", line))
    endings = [e for e in ENDINGS if e in words]
    faults = []
    for name in sorted(rust_names(root) - blood_names(root)):
        if name in words:
            continue
        if any(name.endswith(e) for e in endings):
            continue
        faults.append(
            f"Blood: the function {name} is not in blood/sequences/ and not in Not in this language"
        )
    return faults


def block(page: str, mark: str) -> str:
    """Return the text of the code block that follows MARK in PAGE ('' when missing)."""
    found = re.search(re.escape(mark) + r"\n```\w*\n(.*?)```", page, re.DOTALL)
    return found.group(1) if found else ""


def example_faults(root: Path, output: str) -> list[str]:
    """Compare the program and the output of the page with the built example."""
    page = (root / "blood/README.md").read_text(encoding="utf-8")
    code = (root / "blood/example/example.blood").read_text(encoding="utf-8")
    faults = []
    if block(page, SOURCE_MARK) != code:
        faults.append(
            "Blood: the program on blood/README.md differs from blood/example/example.blood"
        )
    if block(page, OUTPUT_MARK) != output:
        faults.append("Blood: the output on blood/README.md differs from the output of the example")
    return faults


def self_test() -> int:
    """Break a copy of the sources in four ways; each must be caught and named."""
    root = Path(__file__).resolve().parent.parent.parent
    bad = []
    with tempfile.TemporaryDirectory() as tmp:
        copy = Path(tmp)
        (copy / "src").mkdir()
        (copy / "blood/sequences").mkdir(parents=True)
        (copy / "blood/example").mkdir()
        (copy / "src/lib.rs").write_text("pub mod a;\n", encoding="utf-8")
        (copy / "src/a.rs").write_text(
            "pub fn one() {}\npub fn two_ratio() {}\n#[cfg(test)]\nmod t { pub fn hidden() {} }\n",
            encoding="utf-8",
        )
        (copy / "blood/sequences/a.blood").write_text("pub fn one() {}\n", encoding="utf-8")
        code = "namespace example\n"
        out = "a = 1\n"
        page = (
            f"Not in this language: the endings _ratio.\n{SOURCE_MARK}\n```blood\n{code}```\n"
            f"{OUTPUT_MARK}\n```text\n{out}```\n"
        )
        (copy / "blood/README.md").write_text(page, encoding="utf-8")
        (copy / "blood/example/example.blood").write_text(code, encoding="utf-8")
        if name_faults(copy) or example_faults(copy, out):
            bad.append("the good copy fails")
        (copy / "src/a.rs").write_text("pub fn one() {}\npub fn three() {}\n", encoding="utf-8")
        if not any("three" in f for f in name_faults(copy)):
            bad.append("a missing name is not caught")
        (copy / "src/a.rs").write_text("pub fn one() {}\npub fn two_ratio() {}\n", encoding="utf-8")
        (copy / "blood/README.md").write_text(page.replace("_ratio.", "none."), encoding="utf-8")
        if not any("two_ratio" in f for f in name_faults(copy)):
            bad.append("an ending that the line does not name is not caught")
        (copy / "blood/README.md").write_text(page, encoding="utf-8")
        if not example_faults(copy, "a = 2\n"):
            bad.append("a changed output is not caught")
        (copy / "blood/example/example.blood").write_text(code + "// x\n", encoding="utf-8")
        if not example_faults(copy, out):
            bad.append("a changed program is not caught")
    del root
    print("\n".join(bad) or "blood page self-test: ok")
    return 1 if bad else 0


def main() -> int:
    """Run the self-test or one check; return the exit code."""
    args = sys.argv[1:]
    if args == ["--self-test"]:
        return self_test()
    here = Path(__file__).resolve().parent.parent.parent
    if args[:1] == ["names"]:
        faults = name_faults(Path(args[1]) if len(args) > 1 else here)
    elif args[:1] == ["example"] and len(args) > 1:
        root = Path(args[2]) if len(args) > 2 else here
        faults = example_faults(root, Path(args[1]).read_text(encoding="utf-8"))
    else:
        print(__doc__, file=sys.stderr)
        return 2
    if faults:
        print("\n".join(faults), file=sys.stderr)
        return 1
    print("blood page check: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
