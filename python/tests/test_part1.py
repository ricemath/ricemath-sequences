"""Part 1 tests: loader, errors and 20 functions of the ctypes package (plain pytest).

Expected values are read from ``tests/fixtures/values.tsv``, which the generators of
``tools/oracle`` make (AGENTS.md: a fixture value is never typed by hand). They are the exact
integers that the Rust core returns, so equality here is equality of bits.
"""

from __future__ import annotations

import ast
import inspect
import re
import subprocess
import sys
from pathlib import Path

import pytest

import ricemath_sequences as rs

ROOT = Path(__file__).resolve().parents[2]
FUNCTIONS = [n for n in rs.__all__ if inspect.isfunction(getattr(rs, n))]


def _value(text: str) -> int | list[int] | None:
    if text == "none":
        return None
    if text.startswith("["):
        return [int(x) for x in text[1:-1].split(",") if x]
    return int(text)


def _fixture_cases() -> list:
    picked: dict[tuple[str, bool], int] = {}
    cases = []
    lines = (ROOT / "tests" / "fixtures" / "values.tsv").read_text(encoding="utf-8").splitlines()
    for line in lines:
        if line.startswith(("#", "function\t")):
            continue
        name, args, error, out, _ = line.split("\t")
        numbers = [int(x) for x in re.findall(r"-?\d+", args + out)]
        if name not in FUNCTIONS or error != "-" or not all(-(2**63) < x < 2**64 for x in numbers):
            continue
        key = (name, out == "none")
        if picked.get(key, 0) >= (1 if out == "none" else 2):
            continue
        picked[key] = picked.get(key, 0) + 1
        want = _value(out.split(";", 1)[1] if ";" in out else out)
        cases.append(pytest.param(name, [_value(a) for a in args.split(";")], want, id=line))
    return cases


@pytest.mark.parametrize(("name", "args", "want"), _fixture_cases())
def test_function_returns_the_core_value(name: str, args: list, want: object) -> None:
    assert getattr(rs, name)(*args) == want


def test_every_function_has_cases() -> None:
    assert {case.values[0] for case in _fixture_cases()} == set(FUNCTIONS)
    assert len(FUNCTIONS) == 20


# Function, arguments, class, C argument name, zero-based C parameter position.
ERRORS = [
    (rs.totient, (0,), rs.InvalidInputError, "n", 0),
    (rs.berlekamp_massey, ([1, 2, 3], 4, 3, 8), rs.InvalidInputError, "p", 2),
    (rs.catalan, (1000,), rs.SequencesOverflowError, "", 0),
    (rs.polygonal_index, (1, 5), rs.InvalidInputError, "s", 0),
    (rs.factorial, (100,), rs.SequencesOverflowError, "", 0),
    (rs.euler_transform, ([1, 2], 1, 5), rs.InvalidInputError, "out", 2),
]


@pytest.mark.parametrize(("function", "args", "cls", "name", "position"), ERRORS)
def test_error_carries_the_c_status_and_detail(
    function: object, args: tuple, cls: type, name: str, position: int
) -> None:
    with pytest.raises(cls) as caught:
        function(*args)  # type: ignore[operator]
    error = caught.value
    assert isinstance(error, rs.SequencesError)
    assert isinstance(error, ValueError if cls is rs.InvalidInputError else ArithmeticError)
    assert error.position == position
    assert error.status == error.kind + 256 * (position + 1)
    assert error.kind_name == ("invalid_input" if cls is rs.InvalidInputError else "overflow")
    assert error.name == name
    assert error.reason


def test_argument_outside_the_c_type_is_refused() -> None:
    with pytest.raises(OverflowError):
        rs.totient(-1)
    with pytest.raises(OverflowError):
        rs.catalan(2**32)


def test_stub_matches_the_package() -> None:
    tree = ast.parse((ROOT / "python" / "ricemath_sequences" / "__init__.pyi").read_text("utf-8"))
    functions = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    others = {n.name for n in tree.body if isinstance(n, ast.ClassDef)}
    others |= {n.target.id for n in tree.body if isinstance(n, ast.AnnAssign)}  # type: ignore[union-attr]
    for name in rs.__all__:
        obj = getattr(rs, name)
        if inspect.isfunction(obj):
            assert [a.arg for a in functions[name].args.args] == list(
                inspect.signature(obj).parameters
            )
        else:
            assert name in others


def test_version_is_the_crate_version() -> None:
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    assert match
    assert rs.__version__ == match.group(1)


def test_missing_library_fails_the_import() -> None:
    code = "import sys; sys.path.insert(0, sys.argv[1]); import ricemath_sequences"
    done = subprocess.run(  # noqa: S603
        [sys.executable, "-I", "-c", code, str(ROOT / "python")],
        env={"RICEMATH_SEQUENCES_LIB": str(ROOT / "target" / "no-such-library.so")},
        capture_output=True,
        text=True,
        check=False,
    )
    assert done.returncode != 0
    assert "LibraryNotFoundError" in done.stderr
