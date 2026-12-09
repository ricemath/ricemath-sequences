# Copyright (c) 2026 Kevin J. Rice
"""Part 1 tests: loader, errors and 20 functions of the ctypes package (plain pytest).

Expected values are read from ``tests/fixtures/values.tsv``, which the generators of
``tools/oracle`` make (AGENTS.md: a fixture value is never typed by hand). They are the exact
integers that the Rust core returns, so equality here is equality of bits.
"""

from __future__ import annotations

import ast
import asyncio
import inspect
import re
import sys
from pathlib import Path

import pyrmathsequences as rs
import pytest
from pyrmathsequences._functions import _TABLE

ROOT = Path(__file__).resolve().parents[2]
PUBLIC_COUNT = 20
# Part 1 owns the first 20 functions of the table; later parts add their own after them.
FUNCTIONS = [n for n in _TABLE if inspect.isfunction(getattr(rs, n))][:PUBLIC_COUNT]
KEEP = 2  # valid rows per function
BOUND = 2**63  # the fixture rows that fit every C type of this row


def _expect(condition: object, message: str = "expectation failed") -> None:
    if not condition:
        pytest.fail(message)


def _value(text: str) -> int | list[int] | None:
    if text == "none":
        return None
    if text.startswith("["):
        return [int(x) for x in text[1:-1].split(",") if x]
    return int(text)


def _fixture_cases() -> list[object]:
    picked: dict[tuple[str, bool], int] = {}
    cases = []
    lines = (ROOT / "tests" / "fixtures" / "values.tsv").read_text(encoding="utf-8").splitlines()
    for line in lines:
        if line.startswith(("#", "function\t")):
            continue
        name, args, error, out, _ = line.split("\t")
        numbers = [int(x) for x in re.findall(r"-?\d+", args + out)]
        if (
            name not in FUNCTIONS
            or error != "-"
            or not all(-BOUND < x < 2 * BOUND for x in numbers)
        ):
            continue
        key = (name, out == "none")
        if picked.get(key, 0) >= (1 if out == "none" else KEEP):
            continue
        picked[key] = picked.get(key, 0) + 1
        want = _value(out.split(";", 1)[1] if ";" in out else out)
        cases.append(pytest.param(name, [_value(a) for a in args.split(";")], want, id=line))
    return cases


@pytest.mark.parametrize(("name", "args", "want"), _fixture_cases())
def test_function_returns_the_core_value(name: str, args: list[object], want: object) -> None:
    """Each function returns the value that the fixture holds for the Rust core."""
    _expect(getattr(rs, name)(*args) == want)


def test_every_function_has_cases() -> None:
    """All 20 functions of this row are covered."""
    _expect({case.values[0] for case in _fixture_cases()} == set(FUNCTIONS))  # type: ignore[attr-defined]
    _expect(len(FUNCTIONS) == PUBLIC_COUNT)


# Function, arguments, class, C argument name, zero-based C parameter position.
ERRORS = [
    (rs.totient, (0,), rs.InvalidInputError, "n", 0),
    (rs.berlekamp_massey, ([1, 2, 3], 4, 3, 8), rs.InvalidInputError, "p", 2),
    (rs.catalan, (1000,), rs.SequencesOverflowError, "", None),
    (rs.polygonal_index, (1, 5), rs.InvalidInputError, "s", 0),
    (rs.factorial, (100,), rs.SequencesOverflowError, "", None),
    (rs.euler_transform, ([1, 2], 1, 5), rs.InvalidInputError, "out", 2),
]


@pytest.mark.parametrize(("function", "args", "cls", "name", "position"), ERRORS)
def test_error_carries_the_c_status_and_detail(
    function: object,
    args: tuple[object, ...],
    cls: type,
    name: str,
    position: int | None,
) -> None:
    """An error input raises the class with the status, name and position of the C call."""
    with pytest.raises(cls) as caught:
        function(*args)  # type: ignore[operator]
    error = caught.value
    invalid = cls is rs.InvalidInputError
    _expect(isinstance(error, ValueError if invalid else ArithmeticError))
    _expect(error.position == position, f"position {error.position}")
    shift = 0 if position is None else 256 * (position + 1)
    _expect(error.status == error.kind + shift, f"status {error.status}")
    _expect(error.kind_name == ("invalid_input" if invalid else "overflow"))
    _expect(error.name == name, f"name {error.name!r}")
    _expect(error.reason or not invalid)


def test_argument_outside_the_c_type_is_refused() -> None:
    """A Python integer outside the C type raises instead of wrapping."""
    with pytest.raises(OverflowError):
        rs.totient(-1)
    with pytest.raises(OverflowError):
        rs.catalan(2**32)


def test_stub_matches_the_package() -> None:
    """Every name of ``__all__`` is in the stub, with the same parameter names."""
    tree = ast.parse((ROOT / "python" / "pyrmathsequences" / "__init__.pyi").read_text("utf-8"))
    functions = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    others = {n.name for n in tree.body if isinstance(n, ast.ClassDef)}
    others |= {n.target.id for n in tree.body if isinstance(n, ast.AnnAssign)}  # type: ignore[attr-defined]
    for name in vars(rs)["__all__"]:  # the stub does not declare __all__
        obj = getattr(rs, name)
        if inspect.isfunction(obj):
            stub = [a.arg for a in functions[name].args.args]
            _expect(stub == list(inspect.signature(obj).parameters), name)
        else:
            _expect(name in others, name)


def test_version_is_the_crate_version() -> None:
    """``__version__`` comes from the C library and equals the version of Cargo.toml."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    _expect(match)
    _expect(match and rs.__version__ == match.group(1))


def test_missing_library_fails_the_import() -> None:
    """A missing ``RICEMATH_SEQUENCES_LIB`` file makes the import fail, in a subprocess."""

    async def run() -> tuple[int | None, bytes]:
        process = await asyncio.create_subprocess_exec(
            sys.executable,
            "-I",
            "-c",
            "import sys; sys.path.insert(0, sys.argv[1]); import pyrmathsequences",
            str(ROOT / "python"),
            env={"RICEMATH_SEQUENCES_LIB": str(ROOT / "target" / "no-such-library.so")},
            stderr=asyncio.subprocess.PIPE,
        )
        _, stderr = await process.communicate()
        return process.returncode, stderr

    code, stderr = asyncio.run(run())
    _expect(code != 0)
    _expect(b"LibraryNotFoundError" in stderr)
