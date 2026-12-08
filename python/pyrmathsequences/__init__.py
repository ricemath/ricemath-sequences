# Copyright (c) 2026 Kevin J. Rice
"""Exact integer sequences over the C library of ``capi/``, or over the pyo3 module.

The package uses ``pyrmathsequences._native_pyo3`` when it is importable, else the ctypes layer.
Both give the same names, parameters, results and error classes.
"""

from importlib import import_module
from typing import TYPE_CHECKING


class LibraryNotFoundError(OSError):
    """The shared library of ``capi/`` is at none of the searched places.

    Defined here, once, so that both backends raise the same class.
    """


_FUNCTIONS = [
    "bell",
    "berlekamp_massey",
    "big_omega",
    "binomial",
    "binomial_transform",
    "catalan",
    "distinct_partitions_into",
    "divisor_count",
    "divisor_sigma",
    "double_factorial",
    "euler_transform",
    "factorial",
    "fibonacci",
    "fibonacci_index",
    "fibonacci_into",
    "guess_linear_recurrence",
    "inverse_binomial_transform",
    "inverse_euler_transform",
    "inverse_mobius_transform",
    "is_prime",
    "linear_recurrence_nth",
    "linear_recurrence_nth_mod",
    "lucas",
    "mobius",
    "mobius_transform",
    "next_prime",
    "nth_prime",
    "omega",
    "partitions_into",
    "polygonal",
    "polygonal_index",
    "prev_prime",
    "primes_into",
    "pyramidal",
    "stirling1",
    "stirling2",
    "subfactorial",
    "totient",
]
_ERRORS = [
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "SequencesError",
    "SequencesOverflowError",
    "UnknownError",
]

if TYPE_CHECKING:
    # Static names for type checkers; at run time the backend below fills them in.
    from ._errors import (
        InvalidInputError,
        NoValueError,
        NullPointerError,
        PanicError,
        SequencesError,
        SequencesOverflowError,
        UnknownError,
    )
    from ._functions import (
        bell,
        berlekamp_massey,
        big_omega,
        binomial,
        binomial_transform,
        catalan,
        distinct_partitions_into,
        divisor_count,
        divisor_sigma,
        double_factorial,
        euler_transform,
        factorial,
        fibonacci,
        fibonacci_index,
        fibonacci_into,
        guess_linear_recurrence,
        inverse_binomial_transform,
        inverse_euler_transform,
        inverse_mobius_transform,
        is_prime,
        linear_recurrence_nth,
        linear_recurrence_nth_mod,
        lucas,
        mobius,
        mobius_transform,
        next_prime,
        nth_prime,
        omega,
        partitions_into,
        polygonal,
        polygonal_index,
        prev_prime,
        primes_into,
        pyramidal,
        stirling1,
        stirling2,
        subfactorial,
        totient,
    )

try:
    _backend = import_module(f"{__name__}._native_pyo3")
except ImportError:
    _backend = None

if _backend is None:
    from . import _errors, _functions
    from ._native import LIB

    __version__ = LIB.rm_sequences_version().decode("ascii")
    globals().update({name: getattr(_errors, name) for name in _ERRORS})
    globals().update({name: getattr(_functions, name) for name in _FUNCTIONS})
else:
    __version__ = _backend.__version__
    globals().update({name: getattr(_backend, name) for name in (*_ERRORS, *_FUNCTIONS)})

__all__ = [
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "SequencesError",
    "SequencesOverflowError",
    "UnknownError",
    "__version__",
    "bell",
    "berlekamp_massey",
    "big_omega",
    "binomial",
    "binomial_transform",
    "catalan",
    "distinct_partitions_into",
    "divisor_count",
    "divisor_sigma",
    "double_factorial",
    "euler_transform",
    "factorial",
    "fibonacci",
    "fibonacci_index",
    "fibonacci_into",
    "guess_linear_recurrence",
    "inverse_binomial_transform",
    "inverse_euler_transform",
    "inverse_mobius_transform",
    "is_prime",
    "linear_recurrence_nth",
    "linear_recurrence_nth_mod",
    "lucas",
    "mobius",
    "mobius_transform",
    "next_prime",
    "nth_prime",
    "omega",
    "partitions_into",
    "polygonal",
    "polygonal_index",
    "prev_prime",
    "primes_into",
    "pyramidal",
    "stirling1",
    "stirling2",
    "subfactorial",
    "totient",
]
