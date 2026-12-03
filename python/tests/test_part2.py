# Copyright (c) 2026 Kevin J. Rice
"""Part 2 tests: the 18 functions of fibonacci, guess, recurrence, partitions, primes, transform.

Expected values are read from ``tests/fixtures/values.tsv``, which the generators of
``tools/oracle`` make from one run of the Rust core (AGENTS.md: a fixture value is never typed
by hand). They are the exact integers of the Rust core, so equality here is equality of bits.
"""

from __future__ import annotations

import re
from pathlib import Path
from typing import Any

import pytest
import ricemath_sequences as rs

ROOT = Path(__file__).resolve().parents[2]
PART2 = [
    "fibonacci",
    "lucas",
    "fibonacci_into",
    "fibonacci_index",
    "guess_linear_recurrence",
    "linear_recurrence_nth",
    "linear_recurrence_nth_mod",
    "partitions_into",
    "distinct_partitions_into",
    "is_prime",
    "next_prime",
    "prev_prime",
    "primes_into",
    "nth_prime",
    "binomial_transform",
    "inverse_binomial_transform",
    "mobius_transform",
    "inverse_mobius_transform",
]
COUNT = 18
LIMIT = 2**63
KEEP = 2  # first valid rows per function, plus the last valid row and the first "none" row


def _expect(condition: object, message: str = "expectation failed") -> None:
    if not condition:
        pytest.fail(message)


def _value(text: str) -> object:
    if text in {"none", "true", "false"}:
        return {"none": None, "true": True, "false": False}[text]
    if text.startswith("["):
        return [int(x) for x in text[1:-1].split(",") if x]
    return int(text)


def _rows() -> dict[str, list[tuple[str, str, str, str]]]:
    rows: dict[str, list[tuple[str, str, str, str]]] = {name: [] for name in PART2}
    path = ROOT / "tests" / "fixtures" / "values.tsv"
    lines = path.read_text(encoding="utf-8").splitlines()
    for line in lines:
        if line.startswith(("#", "function\t")):
            continue
        name, args, error, out, _ = line.split("\t")
        if name in rows:
            rows[name].append((args, error, out, line))
    return rows


def _fits(text: str) -> bool:
    numbers = re.findall(r"-?\d+", text)
    return all(abs(int(n)) < LIMIT for n in numbers)


def _cases() -> list[object]:
    cases = []
    for name, rows in _rows().items():
        # The C library holds u64 where the fixture holds u128 (fibonacci, lucas, partitions).
        valid = [r for r in rows if r[1] == "-" and _fits(r[0] + ";" + r[2])]
        picked = [*valid[:KEEP], valid[-1]]
        picked += [r for r in valid if r[2] == "none"][:1]
        for args, _, out, line in dict.fromkeys(picked):
            want = _value(out.split(";", 1)[1] if ";" in out else out)
            cases.append(
                pytest.param(name, [_value(a) for a in args.split(";")], want, id=line[:60]),
            )
    return cases


@pytest.mark.parametrize(("name", "args", "want"), _cases())
def test_function_returns_the_core_value(name: str, args: list[object], want: object) -> None:
    """Each function returns the value that the fixture holds for the Rust core."""
    got = getattr(rs, name)(*args)
    _expect(got == want and type(got) is type(want), f"{got!r} != {want!r}")


def test_every_function_has_cases() -> None:
    """All 18 functions of this row are covered."""
    _expect({case.values[0] for case in _cases()} == set(PART2))  # type: ignore[attr-defined]
    _expect(len(PART2) == COUNT)


# Function, arguments, class, C argument name, zero-based C parameter position, kind name.
ERRORS = [
    (rs.fibonacci_into, (188,), rs.SequencesOverflowError, "", None, "overflow"),
    (
        rs.guess_linear_recurrence,
        ([1, 2, 3, 4], 3, 22),
        rs.InvalidInputError,
        "out",
        2,
        "invalid_input",
    ),
    (rs.linear_recurrence_nth, ([], [], 3, 0), rs.InvalidInputError, "coeffs", 0, "invalid_input"),
    (
        rs.linear_recurrence_nth_mod,
        ([1, 1], [0], 3, 7, 2),
        rs.InvalidInputError,
        "init",
        2,
        "invalid_input",
    ),
    (rs.partitions_into, (1460,), rs.SequencesOverflowError, "", None, "overflow"),
    (rs.nth_prime, (0,), rs.InvalidInputError, "n", 0, "invalid_input"),
    (rs.prev_prime, (2,), rs.NoValueError, "", None, "no_value"),
    (rs.binomial_transform, ([1, 2, 3], 2), rs.InvalidInputError, "out", 2, "invalid_input"),
]


@pytest.mark.parametrize("case", ERRORS)
def test_error_carries_the_c_status_and_detail(case: tuple[Any, ...]) -> None:
    """An error input raises the class with the status, name and position of the C call."""
    function, args, cls, name, position, kind = case
    with pytest.raises(cls) as caught:
        function(*args)  # type: ignore[operator]
    error = caught.value
    _expect(error.kind_name == kind, f"kind {error.kind_name}")
    _expect(error.position == position, f"position {error.position}")
    shift = 0 if position is None else 256 * (position + 1)
    _expect(error.status == error.kind + shift, f"status {error.status}")
    _expect(error.name == name, f"name {error.name!r}")
    _expect(error.reason or cls is not rs.InvalidInputError)


def test_u128_argument_outside_the_c_type_is_refused() -> None:
    """A Python integer outside the C type raises instead of wrapping."""
    with pytest.raises(OverflowError):
        rs.fibonacci_index(2**128)
    with pytest.raises(OverflowError):
        rs.fibonacci_index(-1)
