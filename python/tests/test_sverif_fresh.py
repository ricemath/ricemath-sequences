# Copyright (c) 2026 Kevin J. Rice
"""SVERIF F2, Python part: D5.17, D5.18 and D5.19 of docs/sverif/dod.md.

The fresh oracle points come from ``tests/sverif/generated/fresh_points.tsv``, which
``tools/sverif/fresh_points.py`` generates (AGENTS.md: a fixture value is never typed by hand).
Every comparison is exact: the library is integer-only.
"""

from __future__ import annotations

import re
from pathlib import Path

import pyrmsequences as rs
import pytest
from pyrmsequences._errors import _CLASSES, check
from pyrmsequences._native import LIB, PROTOTYPES, Detail

ROOT = Path(__file__).resolve().parents[2]
FRESH = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
HEADER = "function\targs\terror\to\tx"
U64 = 2**64
I128 = 2**127
# The error kinds of the TSV and the class that the Python module raises for each.
KINDS = {
    "Overflow": rs.SequencesOverflowError,
    "NoValue": rs.NoValueError,
    "InvalidInput": rs.InvalidInputError,
}


def _expect(condition: object, message: str = "expectation failed") -> None:
    if not condition:
        pytest.fail(message)


def _value(text: str) -> object:
    if text in {"none", "true", "false"}:
        return {"none": None, "true": True, "false": False}[text]
    if text.startswith("["):
        return [int(x) for x in text[1:-1].split(",") if x]
    return int(text)


def _rows() -> list[tuple[str, str, str, str]]:
    lines = [line for line in FRESH.read_text(encoding="utf-8").splitlines() if line[:1] != "#"]
    _expect(lines[0] == HEADER, f"header {lines[0]!r}")
    rows = []
    for line in lines[1:]:
        columns = line.split("\t")
        _expect(len(columns) == len(HEADER.split("\t")), f"bad row {line!r}")
        rows.append((columns[0], columns[1], columns[2], columns[3]))
    return rows


def _wide(text: str) -> bool:
    """Tell whether the text holds an integer that a u64 C slot cannot hold.

    The C library holds u64 where the Rust core holds u128.
    """
    return any(abs(int(n)) >= U64 for n in re.findall(r"-?\d+", text))


def replay(name: str, args: str, error: str, out: str) -> str:
    """Call the Python module once for one fresh row.

    Returns:
        An empty string when the row equals its O column or its error kind, else a diagnostic.

    """
    function = getattr(rs, name)
    try:
        got = function(*[_value(a) for a in args.split(";")])
    except rs.SequencesError as caught:
        kind, _, field = error.partition(":")
        if kind in KINDS:
            ok = isinstance(caught, KINDS[kind]) and (not field or caught.name == field)
            return "" if ok else f"{name} {args}: {caught!r} is not {error}"
        # A valid Rust row whose value needs u128 where the C slot is u64 overflows in C.
        ok = isinstance(caught, rs.SequencesOverflowError) and _wide(out)
        return "" if ok else f"{name} {args}: {caught!r}, want {out}"
    if error != "-":
        return f"{name} {args}: {got!r}, want error {error}"
    want = _value(out.split(";", 1)[1] if ";" in out else out)
    ok = got == want and type(got) is type(want)
    return "" if ok else f"{name} {args}: {got!r} != {want!r}"


def test_fresh_rows_replay_through_python() -> None:
    """Replay each fresh row through Python (D5.19).

    Given the fresh TSV, when the Python replay runs, then each row equals the O column or its
    error kind.
    """
    rows = _rows()
    differences = [d for row in rows if (d := replay(*row))]
    _expect(not differences, f"{len(differences)} differences\n" + "\n".join(differences[:10]))
    _expect({row[0] for row in rows} == set(PROTOTYPES), "the fresh TSV must cover all 38")
    _expect(any(row[2] != "-" for row in rows), "the fresh TSV must hold error rows")


def test_fresh_replay_detects_a_changed_value_and_kind() -> None:
    """Given a fresh row with a changed O value or error kind, the replay gives a difference."""
    rows = _rows()
    name, args, _, out = next(r for r in rows if r[2] == "-" and re.fullmatch(r"\d+", r[3]))
    _expect(replay(name, args, "-", str(int(out) + 1)), "a changed value must differ")
    name, args, error, out = next(r for r in rows if r[2] == "Overflow")
    _expect(replay(name, args, "NoValue", out), "a changed error kind must differ")
    _expect(not replay(name, args, error, out))


@pytest.mark.parametrize("code", [4, 5, 6])
def test_codes_4_5_6_raise_a_sequences_error(code: int) -> None:
    """Map status codes 4, 5 and 6 to the base error (D5.17).

    Given status codes 4, 5 and 6, when they reach the Python module, then each raises a
    subclass of the base ``SequencesError``.
    """
    _expect(LIB.rm_sequences_error_kind(code) == code, f"kind of code {code}")
    with pytest.raises(rs.SequencesError) as caught:
        check(code, Detail())
    error = caught.value
    _expect(type(error) is _CLASSES[code] and issubclass(type(error), rs.SequencesError))
    _expect(type(error) not in {rs.InvalidInputError, rs.SequencesOverflowError, rs.NoValueError})
    _expect((error.status, error.kind, error.position) == (code, code, None))
    _expect(error.kind_name == LIB.rm_sequences_error_kind_name(code).decode("ascii"))


def test_every_kind_has_a_class() -> None:
    """Given each non-zero kind 1 to 6, the module maps it; kinds 1 to 3 keep their own class."""
    _expect(set(_CLASSES) == set(range(1, 7)), f"kinds {sorted(_CLASSES)}")
    for code, cls in (
        (1, rs.InvalidInputError),
        (2, rs.SequencesOverflowError),
        (3, rs.NoValueError),
    ):
        with pytest.raises(cls):
            check(code, Detail())
    _expect(issubclass(rs.InvalidInputError, ValueError))
    check(0, Detail())  # code 0 raises nothing


def test_ints_at_the_edge_of_each_c_type_pass_without_loss() -> None:
    """Given the largest u64, u128 and i128 values, the call takes them without a wrap (D5.18)."""
    with pytest.raises(rs.SequencesOverflowError):
        rs.next_prime(U64 - 1)  # no prime above u64::MAX fits: the value reached C intact
    below = rs.prev_prime(U64 - 1)
    _expect(U64 - 2**16 < below < U64 and rs.is_prime(below) is True, f"prev_prime {below}")
    _expect(rs.fibonacci_index(2**128 - 1) is None)
    _expect(rs.binomial_transform([I128 - 1], 1) == [I128 - 1])
    _expect(rs.binomial_transform([-I128], 1) == [-I128])


@pytest.mark.parametrize(
    ("function", "args"),
    [
        (rs.totient, (U64,)),
        (rs.totient, (-1,)),
        (rs.next_prime, (2**100,)),
        (rs.binomial, (5, -1)),
        (rs.fibonacci_index, (2**128,)),
        (rs.fibonacci_index, (-1,)),
        (rs.binomial_transform, ([I128], 1)),
        (rs.binomial_transform, ([-I128 - 1], 1)),
        (rs.linear_recurrence_nth, ([1], [1], U64, 1)),
    ],
)
def test_int_out_of_range_raises_overflow_error(function: object, args: tuple[object, ...]) -> None:
    """Refuse an int outside the C type (D5.18).

    Given an int above u64 (or the C type) or below zero, when it is passed, then
    ``OverflowError`` is raised and no value wraps.
    """
    with pytest.raises(OverflowError) as caught:
        function(*args)  # type: ignore[operator]
    _expect(not isinstance(caught.value, rs.SequencesError), "a Python range error, not C")
