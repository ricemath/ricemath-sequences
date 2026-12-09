# Copyright (c) 2026 Kevin J. Rice
"""Replay native fixture records through the Python package with exact ABI bits.

``read_records``, ``decode_line`` and ``compare_call`` are reusable by thread tests.
Argument schemas follow the numbered ABI: N is numeric, U is u64 bits, H and I
are unsigned and signed 128-bit pairs, and brackets denote length-prefixed lists.
"""

from __future__ import annotations

import importlib.machinery
import importlib.util
import os
import re
import struct
import sys
from dataclasses import dataclass, replace
from pathlib import Path
from typing import TYPE_CHECKING
from unittest.mock import patch

import pyrmathsequences as rs
import pytest

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator
    from types import ModuleType

# Each entry names the public callable, integer argument positions/types and output codec.
# Order is the numbered ABI order, independently of the package's internal tables.
FUNCTIONS: dict[str, tuple[Callable[..., object], str, str]] = {
    "totient": (rs.totient, "U", "U"),
    "mobius": (rs.mobius, "U", "N"),
    "divisor_count": (rs.divisor_count, "U", "U"),
    "divisor_sigma": (rs.divisor_sigma, "N U", "U"),
    "omega": (rs.omega, "U", "N"),
    "big_omega": (rs.big_omega, "U", "N"),
    "binomial": (rs.binomial, "U U", "U"),
    "catalan": (rs.catalan, "N", "U"),
    "bell": (rs.bell, "N", "U"),
    "stirling2": (rs.stirling2, "N N", "U"),
    "stirling1": (rs.stirling1, "N N", "U"),
    "berlekamp_massey": (rs.berlekamp_massey, "[U] U N N", "L[U]"),
    "factorial": (rs.factorial, "N", "U"),
    "double_factorial": (rs.double_factorial, "N", "U"),
    "subfactorial": (rs.subfactorial, "N", "U"),
    "polygonal": (rs.polygonal, "N U", "U"),
    "pyramidal": (rs.pyramidal, "N U", "U"),
    "polygonal_index": (rs.polygonal_index, "N U", "?U"),
    "euler_transform": (rs.euler_transform, "[I] N N", "[I]"),
    "inverse_euler_transform": (rs.inverse_euler_transform, "[I] N N", "[I]"),
    "fibonacci": (rs.fibonacci, "N", "U"),
    "lucas": (rs.lucas, "N", "U"),
    "fibonacci_into": (rs.fibonacci_into, "N", "[U]"),
    "fibonacci_index": (rs.fibonacci_index, "H", "?N"),
    "guess_linear_recurrence": (rs.guess_linear_recurrence, "[I] N N", "?L[I]"),
    "linear_recurrence_nth": (rs.linear_recurrence_nth, "[I] [I] U N", "I"),
    "linear_recurrence_nth_mod": (rs.linear_recurrence_nth_mod, "[U] [U] U U N", "U"),
    "partitions_into": (rs.partitions_into, "N", "[U]"),
    "distinct_partitions_into": (rs.distinct_partitions_into, "N", "[U]"),
    "primes_into": (rs.primes_into, "N", "[U]"),
    "is_prime": (rs.is_prime, "U", "N"),
    "next_prime": (rs.next_prime, "U", "U"),
    "prev_prime": (rs.prev_prime, "U", "U"),
    "nth_prime": (rs.nth_prime, "N", "U"),
    "binomial_transform": (rs.binomial_transform, "[I] N", "[I]"),
    "inverse_binomial_transform": (rs.inverse_binomial_transform, "[I] N", "[I]"),
    "mobius_transform": (rs.mobius_transform, "[I] N", "[I]"),
    "inverse_mobius_transform": (rs.inverse_mobius_transform, "[I] N", "[I]"),
}
MASK = (1 << 64) - 1
ENV = "RICEMATH_SEQUENCES_RESULTS"
COLUMN_COUNT = 9
PYO3_ENV = "RICEMATH_SEQUENCES_PYO3"
PYO3_NAME = "pyrmathsequences._native_pyo3"
PYO3_DEFAULT = (
    Path(__file__).resolve().parents[2] / "target" / "pyo3" / "release" / "lib_native_pyo3.so"
)


def _expect(condition: object, message: str) -> None:
    if not condition:
        pytest.fail(message)


@dataclass(frozen=True)
class Record:
    """One validated native R line, retaining bit patterns rather than floats."""

    name: str
    case: int
    arguments: tuple[int, ...]
    results: tuple[int, ...]
    status: int
    field: str


def _words(text: str) -> tuple[int, ...]:
    if text == "-":
        return ()
    words = text.split(",")
    _expect(all(re.fullmatch(r"[0-9a-f]{16}", word) for word in words), "invalid bit word")
    return tuple(int(word, 16) for word in words)


def decode_line(line: str) -> Record:
    """Decode an R line, verifying the type and numbered function name.

    Returns:
        A record with exact integer bit patterns.

    """
    columns = line.split("\t")
    _expect(len(columns) == COLUMN_COUNT, "R line must have nine columns")
    tag, kind, number, name, case, arguments, results, status, field = columns
    _expect((tag, kind) == ("R", "f64"), "expected R f64 record")
    _expect(name in FUNCTIONS, f"missing function table entry: {name}")
    _expect(tuple(FUNCTIONS).index(name) == int(number), f"function number/name: {name}")
    return Record(name, int(case), _words(arguments), _words(results), int(status), field)


def read_records() -> tuple[list[Record], int]:
    """Read the explicitly supplied native result file; never skip absent input.

    Returns:
        All records and the END count.

    """
    path = os.environ.get(ENV)
    _expect(path, f"{ENV} must name the native fixture_results.tsv")
    records = []
    end = None
    for line in Path(str(path)).read_text(encoding="utf-8").splitlines():
        _expect(end is None, "record or duplicate END after END")
        if line.startswith("END "):
            end = int(line.removeprefix("END "))
        else:
            record = decode_line(line)
            _expect(record.case == len(records) + 1, "case order differs")
            records.append(record)
    if end is None:
        pytest.fail("missing END count")
    return records, end


def _numeric(word: int) -> int:
    value = struct.unpack("<d", word.to_bytes(8, "little"))[0]
    _expect(value.is_integer(), "numeric slot must be an integer")
    return int(value)


def _scalar(words: Iterator[int], kind: str) -> int:
    low = next(words)
    if kind == "N":
        return _numeric(low)
    if kind == "U":
        return low
    _expect(kind in {"H", "I"}, f"unknown scalar codec: {kind}")
    value = low | (next(words) << 64)
    return value - (1 << 128) if kind == "I" and value & (1 << 127) else value


def decode_arguments(record: Record) -> list[int | list[int]]:
    """Decode ABI slots into positional arguments for the public Python call.

    Returns:
        Python integers and lists, without a float conversion of integer bit slots.

    """
    words = iter(record.arguments)
    arguments = []
    for kind in FUNCTIONS[record.name][1].split():
        if kind.startswith("["):
            count = _scalar(words, "N")
            _expect(count >= 0, "negative list length")
            arguments.append([_scalar(words, kind[1]) for _ in range(count)])
        else:
            arguments.append(_scalar(words, kind))
    _expect(next(words, None) is None, "unused argument slots")
    return arguments


def _number_bits(value: int) -> int:
    return int.from_bytes(struct.pack("<d", float(value)), "little")


def _encode(value: object, codec: str) -> tuple[int, ...]:
    if codec.startswith("?"):
        prefix = (_number_bits(int(value is not None)),)
        return prefix if value is None else prefix + _encode(value, codec[1:])
    if isinstance(value, list):
        prefix = (_number_bits(len(value)),) if codec.startswith("L") else ()
        item = codec.removeprefix("L")[1:-1]
        return prefix + tuple(word for element in value for word in _encode(element, item))
    if not isinstance(value, int):
        pytest.fail(f"unexpected result type: {type(value)}")
    integer = int(value)
    if codec == "N":
        return (_number_bits(integer),)
    if codec == "U":
        return (integer,)
    _expect(codec == "I", f"unknown result codec: {codec}")
    return (integer & MASK, (integer >> 64) & MASK)


def compare_call(record: Record, module: ModuleType | None = None) -> str:
    """Call Python once and compare status, exact output bits and detail field.

    ``module`` is a backend module such as ``pyrmathsequences._native_pyo3``; the default
    is the public package.

    Returns:
        An empty string on equality, otherwise a diagnostic identifying the case.

    """
    function, _, codec = FUNCTIONS[record.name]
    if module is not None:
        function = getattr(module, record.name)
    error_class = rs.SequencesError if module is None else module.SequencesError
    try:
        result = function(*decode_arguments(record))
    except error_class as error:
        actual = (error.status, (), error.name or "-")
    else:
        actual = (0, _encode(result, codec), "-")
    expected = (record.status, record.results, record.field)
    return "" if actual == expected else f"{record.name} case {record.case}: {actual} != {expected}"


def test_fixture_rows_replay() -> None:
    """Given native records, calling Python preserves status, result bits and field."""
    records, _ = read_records()
    differences = [difference for record in records if (difference := compare_call(record))]
    _expect(not differences, f"{len(differences)} differences\n" + "\n".join(differences[:10]))


def pyo3_module() -> ModuleType:
    """Return the pyo3 module: the one the package uses, else the built file in target/pyo3.

    Returns:
        The extension module ``pyrmathsequences._native_pyo3``.

    Raises:
        ImportError: No module spec can be made for the file.

    """
    backend = vars(rs).get("_backend")
    if backend is not None:
        return backend
    module = sys.modules.get(PYO3_NAME)
    if module is not None:
        return module
    path = os.environ.get(PYO3_ENV) or str(PYO3_DEFAULT)
    loader = importlib.machinery.ExtensionFileLoader(PYO3_NAME, path)
    spec = importlib.util.spec_from_file_location(PYO3_NAME, path, loader=loader)
    if spec is None:
        raise ImportError(path)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    sys.modules[PYO3_NAME] = module
    return module


def test_replay_pyo3_equal_bits() -> None:
    """Given native records, the pyo3 module gives equal status, result bits and field.

    The library is integer-only, so each f64 record holds the one integer form; the f32
    form reduces to the same bits.
    """
    module = pyo3_module()
    _expect(module.__name__ == PYO3_NAME, module.__name__)
    records, count = read_records()
    _expect(len(records) == count and count > 0, "END count differs from R count or is empty")
    differences = [difference for record in records if (difference := compare_call(record, module))]
    _expect(not differences, f"{len(differences)} differences\n" + "\n".join(differences[:10]))
    success = next(record for record in records if record.status == 0 and record.results)
    changed = replace(success, results=(success.results[0] ^ 1, *success.results[1:]))
    _expect(compare_call(changed, module), "a changed result bit must give a difference")


def test_every_function_covered() -> None:
    """Given the stream, every function has an adapter and END counts every record."""
    records, count = read_records()
    _expect(len(records) == count and count > 0, "END count differs from R count or is empty")
    _expect({record.name for record in records} == set(FUNCTIONS), "function coverage differs")


def test_missing_results_fails() -> None:
    """Given no results variable, reading the stream fails and names the variable."""
    with patch.dict(os.environ):
        os.environ.pop(ENV, None)
        with pytest.raises(pytest.fail.Exception, match=ENV):
            read_records()


def test_comparison_detects_changed_bits_status_and_field() -> None:
    """Given altered native expectations, each compared component causes a difference."""
    records, _ = read_records()
    success = next(record for record in records if record.status == 0 and record.results)
    error = next(record for record in records if record.status != 0 and record.field != "-")
    changed_bits = (success.results[0] ^ 1, *success.results[1:])
    for record in (
        replace(success, results=changed_bits),
        replace(success, status=error.status),
        replace(error, status=error.status + 1),
        replace(error, field=error.field + "_changed"),
    ):
        difference = compare_call(record)
        _expect(record.name in difference and f"case {record.case}" in difference, difference)
