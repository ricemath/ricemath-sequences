"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs and has the keys below, a `read:`
value for each citation, the routes O and P each with a test file, and route X with a test
file or an `x_note` line that says why there is none. Each function of a spec has rows in
tests/fixtures/values.tsv. Each `pub fn` of a function module is in the `functions` list of
exactly one spec of that module, and each function of the fixture file is in a spec. A spec
has status `implemented` exactly when all its functions exist (a part is an error), and then
its test file exists.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = ["fibonacci", "combinatorial", "elementary", "partitions", "primes", "arithmetic",
           "transform", "euler_transform", "berlekamp_massey", "linear_recurrence", "guess"]
KEYS = ["name", "module", "status", "row", "functions", "signatures", "summary", "fixture", "oeis",
        "formula", "range_note", "citations", "validation", "types"]
READ = {"direct", "via", "none"}


def fixture_functions() -> set[str]:
    """Return the function names of tests/fixtures/values.tsv."""
    path = ROOT / "tests" / "fixtures" / "values.tsv"
    lines = [ln for ln in path.read_text(encoding="utf-8").splitlines() if not ln.startswith("#")]
    return {ln.split("\t", 1)[0] for ln in lines[1:]}


def generated_functions(fixture: str) -> set[str] | None:
    """Return the function names of tests/<fixture> (`generated/x.tsv`), or None."""
    if not fixture.startswith("generated/") or not fixture.endswith(".tsv"):
        return None
    path = ROOT / "tests" / fixture
    if not path.is_file():
        return None
    rows = [ln for ln in path.read_text(encoding="utf-8").splitlines() if not ln.startswith("#")]
    return {ln.split("\t")[0] for ln in rows[1:]}


def check_fixture_rows(fn: str, fixture: str, values_fns: set[str], where: object) -> list[str]:
    """Return the faults of the fixture of one function of a spec."""
    own = generated_functions(fixture)
    if own is None and fixture != "values.tsv":
        return [f"{where}: fixture must be values.tsv or a generated/*.tsv file"]
    if fn not in (values_fns if own is None else own):
        return [f"{where}: {fn} has no rows in {fixture}"]
    return []


def module_functions(errors: list[str]) -> dict[str, str]:
    """Return the public functions of the function modules (name to module)."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns: dict[str, str] = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        for name in re.findall(r"^pub (?:const )?fn (\w+)", path.read_text(encoding="utf-8"),
                               re.MULTILINE):
            fns[name] = mod
    return fns


def check_citations_and_routes(text: str, top: dict, where: pathlib.Path) -> list[str]:
    """Return the faults of the citations and of the validation routes of a spec."""
    errors = []
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    if (len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE))
            != len(re.findall(r"^\s+via:", text, re.MULTILINE))):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    want = ["O", "P", "X"] if "X" in routes else ["O", "P"]
    if sorted(routes) != want or len(tests) != len(want):
        errors.append(f"{where}: needs the routes O and P (and X or an x_note), each with a test")
    if "X" not in routes and "x_note" not in top:
        errors.append(f"{where}: no route X and no x_note")
    return errors


def check_status(head: tuple[list[str], str, str], text: str, fns: dict[str, str],
                 where: pathlib.Path) -> list[str]:
    """Return the faults of the status (head: functions, module, status) of a spec."""
    listed, mod, status = head
    exist = [fns.get(f) == mod for f in listed]
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if status not in ("planned", "implemented"):
        return [f"{where}: status must be planned or implemented"]
    if any(exist) and not all(exist):
        return [f"{where}: only some of {listed} exist in src/{mod}.rs"]
    if all(exist) != (status == "implemented"):
        return [f"{where}: status {status}, but the functions in src/{mod}.rs exist: {all(exist)}"]
    if status == "implemented":
        return [f"{where}: test file {t} missing" for t in set(tests) if not (ROOT / t).is_file()]
    return []


def check_spec(spec: pathlib.Path, ctx: dict) -> list[str]:
    """Return the faults of one spec file."""
    errors: list[str] = []
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    where = spec.relative_to(ROOT)
    missing = [k for k in KEYS if k not in top]
    if missing:
        return [f"{where}: missing keys {missing}"]
    name, mod, status = top["name"], top["module"], top["status"]
    if spec.stem != name:
        errors.append(f"{where}: file name differs from name {name}")
    if mod not in MODULES:
        errors.append(f"{where}: module {mod} is not a function module")
    listed = [f.strip() for f in top["functions"].strip("[]").split(",") if f.strip()]
    if not listed:
        errors.append(f"{where}: functions list is empty")
    for f in listed:
        if f in ctx["owner"]:
            errors.append(f"{where}: {f} is also in {ctx['owner'][f]}")
        ctx["owner"][f] = where
        if not re.search(rf"pub fn {f}[<(]", text):
            errors.append(f"{where}: signatures do not name pub fn {f}")
        errors += check_fixture_rows(f, top["fixture"].strip(), ctx["fixture"], where)
    errors += check_citations_and_routes(text, top, where)
    errors += check_status((listed, mod, status), text, ctx["fns"], where)
    return errors


def main() -> None:
    """Check every spec; print the faults and exit 1, or print a summary."""
    errors: list[str] = []
    fns = module_functions(errors)
    ctx = {"owner": {}, "fns": fns, "fixture": fixture_functions()}
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        errors += check_spec(spec, ctx)
    owner = ctx["owner"]
    errors += [f"src/{mod}.rs: pub fn {n} is in no spec" for n, mod in fns.items()
               if n not in owner]
    errors += [f"tests/fixtures: function {n} is in no spec" for n in sorted(ctx["fixture"])
               if n not in owner]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_specs: {len(specs)} specs, {len(owner)} functions, {len(fns)} implemented, "
          "all consistent")


if __name__ == "__main__":
    main()
