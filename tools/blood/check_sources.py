"""Check the native rules of the Blood workspace.

Use: python3 -I tools/blood/check_sources.py [ROOT] | --self-test.

Prints the count of `test "` lines on success. Every fault names its file.
"""

import re
import shutil
import sys
import tempfile
from pathlib import Path

MATH = [
    "exp",
    "exp2",
    "expm1",
    "ln",
    "log1p",
    "log2",
    "log10",
    "pow",
    "sin",
    "cos",
    "sin_cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "sinh",
    "cosh",
    "tanh",
    "cbrt",
    "hypot",
    "erf",
    "erfc",
]
CALL = re.compile(r"\b(?:std\.)?(?:\w+\.)*(" + "|".join(MATH) + r")\s*\(")
WORKSPACE = 'Workspace { members: ["sequences", "check", "example", "bench"], toolchain: "0.0.25" }'


def code(text: str) -> str:
    """Return the text without `//` comments and without string contents."""
    lines = []
    for line in text.splitlines():
        plain = re.sub(r'"(?:[^"\\]|\\.)*"', '""', line)
        lines.append(plain.split("//", 1)[0])
    return "\n".join(lines)


def file_faults(root: Path, path: Path, faults: list[str]) -> int:
    """Append the faults of one file of blood/; return its count of tests."""
    name = str(path.relative_to(root))
    if path.name == "package.blood" and re.search(r"\bffi\b", code(path.read_text())):
        faults.append(f"{name}: ffi entry")
    if path.suffix != ".blood":
        return 0
    body = code(path.read_text())
    if re.search(r"\bextern\b", body):
        faults.append(f"{name}: extern")
    if path.parent == root / "blood" / "sequences":
        if "std.sys." in body and not path.stem.endswith("_tests"):
            faults.append(f"{name}: std.sys. in a non-test file")
        faults.extend(
            f"{name}: forbidden standard-library math call {hit}" for hit in CALL.findall(body)
        )
    return len(re.findall(r'^\s*test "', path.read_text(), re.MULTILINE))


def check(root: Path, cargo: Path) -> tuple[list[str], int]:
    """Return the faults of the folder blood/ in ROOT and the count of tests."""
    blood = root / "blood"
    faults: list[str] = []
    ws = blood / "workspace.blood"
    if not ws.is_file() or ws.read_text().strip() != WORKSPACE:
        faults.append(f"{ws.relative_to(root)}: missing or wrong compiler pin (toolchain 0.0.25)")
    lib = blood / "sequences" / "package.blood"
    text = lib.read_text() if lib.is_file() else ""
    version = re.search(r'^version = "([^"]+)"', cargo.read_text(), re.MULTILINE)
    want = version[1] if version else "?"
    if f'version: "{want}"' not in text:
        faults.append(f"{lib.relative_to(root)}: version differs from Cargo.toml ({want})")
    if not re.search(r"caps:\s*\[\s*\]", text):
        faults.append(f"{lib.relative_to(root)}: caps must be empty")
    if re.search(r"\b(deps|test_deps)\b", text):
        faults.append(f"{lib.relative_to(root)}: the library has deps or test_deps")
    bench = blood / "bench" / "package.blood"
    btext = code(bench.read_text()) if bench.is_file() else ""
    if not re.search(r"caps:\s*\[\s*\]", btext):
        faults.append(f"{bench.relative_to(root)}: missing, or caps not empty")
    if re.findall(r"Dep \{ name: \"([^\"]*)\"", bench.read_text() if bench.is_file() else "") != ["ricemath_sequences"]:
        faults.append(f"{bench.relative_to(root)}: deps must be only ricemath_sequences")
    tests = 0
    for path in sorted(blood.rglob("*")):
        if ".blood" not in path.parts and path.is_file():
            tests += file_faults(root, path, faults)
    return faults, tests


def self_test(root: Path) -> int:
    """Copy the workspace, break it in several ways and require each fault to name its file."""
    cargo = root / "Cargo.toml"
    cases = {
        "sequences/package.blood": [
            'Package { name: "ricemath_sequences", version: "0.1.2", caps: [], ffi: [] }',
            'Package { name: "ricemath_sequences", version: "0.1.3", caps: [] }',
            'Package { name: "ricemath_sequences", version: "0.1.2", caps: [.Fs] }',
            'Package { name: "ricemath_sequences", version: "0.1.2", caps: [], deps: [] }',
        ],
        "bench/package.blood": [
            'Package { name: "bench", entry: "bench.bench_fibonacci", deps: [Dep { name: "ricemath_sequences" }], caps: [], ffi: [] }',
            'Package { name: "bench", entry: "bench.bench_fibonacci", deps: [Dep { name: "ricemath_sequences" }], caps: [.Fs] }',
            'Package { name: "bench", entry: "bench.bench_fibonacci", deps: [], caps: [] }',
        ],
        "workspace.blood": ['Workspace { members: ["sequences", "check"] }'],
        "bench/bench.blood": ["extern fn f()\n"],
        "sequences/uint.blood": [
            "extern fn f()\n",
            "fn g() { std.sys.Fs.x() }\n",
            "fn h() { std.math.sin(1) }\n",
        ],
    }
    bad = []
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp) / "base"
        shutil.copytree(root / "blood", base / "blood", ignore=shutil.ignore_patterns(".blood"))
        if check(base, cargo)[0]:
            bad.append("the unchanged workspace fails")
        for rel, texts in cases.items():
            for text in texts:
                copy = Path(tmp) / "copy"
                shutil.copytree(base, copy)
                target = copy / "blood" / rel
                target.write_text(
                    text if rel.endswith("package.blood") or rel == "workspace.blood" else target.read_text() + text
                )
                faults = check(copy, cargo)[0]
                if not any(f"blood/{rel}" in fault for fault in faults):
                    bad.append(f"{rel}: not caught: {text.strip()[:30]}")
                shutil.rmtree(copy)
    print("\n".join(bad) or "blood sources self-test: ok")
    return 1 if bad else 0


def main() -> int:
    """Run the self-test or check the folder."""
    root = Path(__file__).resolve().parent.parent.parent
    if sys.argv[1:] == ["--self-test"]:
        return self_test(root)
    if len(sys.argv) > 1:
        root = Path(sys.argv[1])
    faults, tests = check(root, root / "Cargo.toml")
    if faults:
        print("\n".join(f"Blood: {f}" for f in faults), file=sys.stderr)
        return 1
    print(tests)
    return 0


if __name__ == "__main__":
    sys.exit(main())
