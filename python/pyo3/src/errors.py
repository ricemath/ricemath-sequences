# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: INP001 - Rust source, not a package: lib.rs embeds this file with include_str!.
"""Exception classes of pyrmsequences._native_pyo3, as in pyrmsequences/_errors.py.

The Rust module runs this source once at import and exports each class. The names,
bases, fields and status numbers equal those of the ctypes layer.
"""

from __future__ import annotations

from typing import Protocol

_POSITIONED = 256  # the smallest status that names a parameter
_EXPECTED, _FOUND, _INDEX, _EXPECTED_VALUE, _FOUND_VALUE = 1, 2, 4, 8, 16


class Detail(Protocol):
    """The fields of one error detail, as in the C struct ``RmSequencesErrorDetail``."""

    set: int
    expected: int
    found: int
    index: int
    expected_value: float
    found_value: float
    field: bytes
    reason: bytes


class SequencesError(Exception):
    """Base class: status, kind and the text of the detail of one failed call."""

    def __init__(self, status: int, kind_name: str, detail: Detail) -> None:
        """Copy the fields of the detail that the Rust layer populated."""
        self.status = status
        self.kind = status & 255
        self.kind_name = kind_name
        self.name = detail.field.decode("utf-8", "replace")
        self.reason = detail.reason.decode("utf-8", "replace")
        self.position = (status >> 8) - 1 if status >= _POSITIONED else None
        self.set = detail.set
        self.expected = detail.expected if detail.set & _EXPECTED else None
        self.found = detail.found if detail.set & _FOUND else None
        self.index = detail.index if detail.set & _INDEX else None
        self.expected_value = detail.expected_value if detail.set & _EXPECTED_VALUE else None
        self.found_value = detail.found_value if detail.set & _FOUND_VALUE else None
        super().__init__(f"{kind_name}: {self.name}: {self.reason}")


class InvalidInputError(SequencesError, ValueError):
    """Kind 1: a domain or buffer-length error."""


class SequencesOverflowError(SequencesError, ArithmeticError):
    """Kind 2: the exact result or a required intermediate does not fit."""


class NoValueError(SequencesError, ArithmeticError):
    """Kind 3: the core cannot supply a value."""


class NullPointerError(SequencesError, ValueError):
    """Kind 4: a required pointer is null."""


class PanicError(SequencesError):
    """Kind 5: an internal panic was caught."""


class UnknownError(SequencesError):
    """Kind 6: an unknown core error variant."""
