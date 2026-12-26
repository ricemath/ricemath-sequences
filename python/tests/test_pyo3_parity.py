# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, every public function behaves the same.

The library is integer-only: each function has one integer form, so the f64 and f32
forms of the task reduce to the one form that the ctypes layer has.
"""

from __future__ import annotations

import ast
import importlib.machinery
import importlib.util
import inspect
import os
import sys
from array import array
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmathsequences
from pyrmathsequences import _functions

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

ENV = "RICEMATH_SEQUENCES_PYO3"
ROOT = Path(__file__).resolve().parents[2]
DEFAULT = ROOT / "target" / "pyo3" / "release" / "lib_native_pyo3.so"
NAME = "pyrmathsequences._native_pyo3"
STUBS = ROOT / "python" / "pyrmathsequences" / "__init__.pyi"
NAMES = tuple(vars(_functions)["_TABLE"])  # the public function names of the ctypes layer
BIG = 2**64 - 1

# One invalid input per public function; the core rejects each with an error.
INVALID: dict[str, tuple[object, ...]] = {
    "totient": (0,),
    "mobius": (0,),
    "divisor_count": (0,),
    "divisor_sigma": (0, 0),
    "omega": (0,),
    "big_omega": (0,),
    "berlekamp_massey": ([1, 2, 3], 1, 4, 16),
    "binomial": (200, 100),
    "catalan": (200,),
    "bell": (200,),
    "stirling2": (200, 100),
    "stirling1": (200, 100),
    "factorial": (200,),
    "double_factorial": (200,),
    "subfactorial": (200,),
    "polygonal": (2, 5),
    "pyramidal": (2, 5),
    "polygonal_index": (2, 5),
    "euler_transform": ([1, 2, 3], 1, 1),
    "inverse_euler_transform": ([1, 2, 3], 1, 1),
    "fibonacci": (200,),
    "lucas": (200,),
    "fibonacci_into": (200,),
    "fibonacci_index": (-1,),
    "guess_linear_recurrence": ([1, 2, 3], 0, 0),
    "linear_recurrence_nth": ([1], [1, 2], 5, 0),
    "linear_recurrence_nth_mod": ([1], [1], 5, 0, 4),
    "partitions_into": (1000,),
    "distinct_partitions_into": (10000,),
    "is_prime": (-1,),
    "next_prime": (BIG,),
    "prev_prime": (2,),
    "primes_into": (-1,),
    "nth_prime": (0,),
    "binomial_transform": ([1, 2], 0),
    "inverse_binomial_transform": ([1, 2], 0),
    "is_prime_u128": (-1,),
    "radical": (0,),
    "abc_quality": (0, 0, 0),
    "mobius_transform": ([1, 2], 0),
    "inverse_mobius_transform": ([1, 2], 0),
}
# Slice functions: a call that takes the buffer as its first argument.
SLICE_CALLS: dict[str, Callable[[object], tuple[object, ...]]] = {
    "berlekamp_massey": lambda s: (s, 1_000_000_007, 8, 64),
    "euler_transform": lambda s: (s, 8, 64),
    "inverse_euler_transform": lambda s: (s, 8, 64),
    "guess_linear_recurrence": lambda s: (s, 8, 256),
    "linear_recurrence_nth": lambda s: (s, s, 6, 64),
    "linear_recurrence_nth_mod": lambda s: (s, s, 6, 1_000_000_007, 64),
    "binomial_transform": lambda s: (s, 8),
    "inverse_binomial_transform": lambda s: (s, 8),
    "mobius_transform": lambda s: (s, 8),
    "inverse_mobius_transform": lambda s: (s, 8),
}


def _expect(condition: object, message: object = "") -> None:
    if not condition:
        raise AssertionError(message)


def _load() -> ModuleType:
    """Load the built extension module from RICEMATH_SEQUENCES_PYO3 or target/pyo3."""
    module = sys.modules.get(NAME)
    if module is not None:
        return module
    path = os.environ.get(ENV) or str(DEFAULT)
    loader = importlib.machinery.ExtensionFileLoader(NAME, path)
    spec = importlib.util.spec_from_file_location(NAME, path, loader=loader)
    if spec is None:
        raise ImportError(path)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    sys.modules[NAME] = module
    return module


# Every exception class a public function can raise; the test compares each of them.
_COMPARED_ERRORS = (
    pyrmathsequences.SequencesError,
    ArithmeticError,
    BufferError,
    LookupError,
    OSError,
    RuntimeError,
    TypeError,
    ValueError,
)


def _outcome(function: Callable[..., object], args: tuple[object, ...]) -> tuple[object, ...]:
    """Return the result, or the class name, MRO names, fields and text of the exception."""
    try:
        return ("value", function(*args))
    except _COMPARED_ERRORS as error:
        fields = tuple(
            getattr(error, key, None)
            for key in ("status", "kind", "kind_name", "name", "reason", "position", "set")
        )
        mro = tuple(c.__name__ for c in type(error).__mro__)
        return ("error", mro, fields, str(error))


def _signature(function: Callable[..., object]) -> list[tuple[str, object, object]]:
    return [(p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()]


def test_public_names_and_signatures_match() -> None:
    """Given both layers, each ctypes name is in the pyo3 module with the same signature."""
    native = _load()
    _expect(len(NAMES) == len(INVALID), "the invalid-input table misses a function")
    for name in NAMES:
        _expect(hasattr(native, name), name)
        ours, theirs = getattr(native, name), getattr(_functions, name)
        _expect(_signature(ours) == _signature(theirs), (name, _signature(ours)))


def test_error_classes_match_per_function() -> None:
    """Given an invalid input, both layers raise the same class, status, fields and text."""
    native = _load()
    for name, args in INVALID.items():
        theirs = _outcome(getattr(_functions, name), args)
        ours = _outcome(getattr(native, name), args)
        _expect(theirs[0] == "error", (name, theirs))
        _expect(ours == theirs, (name, ours, theirs))


def test_buffer_inputs_equal_bits() -> None:
    """Given bytes, array.array and memoryview inputs, the results equal the ctypes results."""
    native = _load()
    values = [1, 1, 2, 3, 5, 8, 13, 21]
    inputs: list[object] = [bytes(values), bytearray(values)]
    for code in "BHILQbhilq":
        inputs += [array(code, values), memoryview(array(code, values))]
    for name, call in SLICE_CALLS.items():
        for given in inputs:
            theirs = _outcome(getattr(_functions, name), call(given))
            ours = _outcome(getattr(native, name), call(given))
            _expect(theirs[0] == "value", (name, given, theirs))
            _expect(ours == theirs, (name, given, ours, theirs))


def test_buffer_edge_cases() -> None:
    """Given empty, wrong item type and non-contiguous buffers, both layers agree."""
    native = _load()
    inputs: list[object] = [
        b"",
        array("Q"),
        memoryview(b""),
        array("d", [1.0, 2.0]),
        array("f", [1.0]),
        memoryview(array("Q", range(1, 17)))[::2],
        memoryview(array("q", range(-8, 8)))[::-3],
        memoryview(bytes(range(8))).cast("B", (2, 4)),
        array("q", [-1, 2]),
    ]
    for name, call in SLICE_CALLS.items():
        for given in inputs:
            theirs = _outcome(getattr(_functions, name), call(given))
            ours = _outcome(getattr(native, name), call(given))
            _expect(ours == theirs, (name, given, ours, theirs))


def test_stubs_cover_public_names() -> None:
    """Given __init__.pyi, every public name has a stub with the package signature."""
    tree = ast.parse(STUBS.read_text(encoding="utf-8"))
    stubs = {
        node.name: node
        for node in tree.body
        if isinstance(node, (ast.FunctionDef, ast.ClassDef, ast.AnnAssign))
        and hasattr(node, "name")
    }
    for node in tree.body:
        if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            stubs[node.target.id] = node
    for name in pyrmathsequences.__all__:
        _expect(name in stubs, name)
        value = getattr(pyrmathsequences, name)
        if inspect.isclass(value) or isinstance(value, str):
            continue
        stub = stubs[name]
        _expect(isinstance(stub, ast.FunctionDef), name)
        params = [a.arg for a in stub.args.args] if isinstance(stub, ast.FunctionDef) else []
        _expect(params == list(inspect.signature(value).parameters), (name, params))
