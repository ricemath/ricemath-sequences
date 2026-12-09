# Copyright (c) 2026 Kevin J. Rice
"""Given the pyo3 module, ``import pyrmathsequences`` prefers it, else uses the ctypes layer."""

from __future__ import annotations

import importlib
import sys
from typing import TYPE_CHECKING

from tests.test_pyo3_parity import NAME, NAMES, _load

if TYPE_CHECKING:
    from types import ModuleType

PACKAGE = "pyrmathsequences"


def _expect(condition: object, message: object = "") -> None:
    if not condition:
        raise AssertionError(message)


def _fresh_package(native: ModuleType | None) -> ModuleType:
    """Import a fresh pyrmathsequences with the pyo3 module present or blocked (None)."""
    for key in [k for k in sys.modules if k == PACKAGE or k.startswith(f"{PACKAGE}.")]:
        del sys.modules[key]
    sys.modules[NAME] = native  # type: ignore[assignment]  # None blocks the import
    return importlib.import_module(PACKAGE)


def test_import_prefers_pyo3_else_ctypes() -> None:
    """Given the module importable, functions come from it; given it blocked, from ctypes."""
    native = _load()
    saved = dict(sys.modules)
    try:
        package = _fresh_package(native)
        for name in NAMES:
            _expect(getattr(package, name) is getattr(native, name), name)
        _expect(package.SequencesError is native.SequencesError, "error classes")
        _expect(package.__version__ == native.__version__, package.__version__)
        package = _fresh_package(None)
        functions = sys.modules[f"{PACKAGE}._functions"]
        errors = sys.modules[f"{PACKAGE}._errors"]
        for name in NAMES:
            _expect(getattr(package, name) is getattr(functions, name), name)
        _expect(package.SequencesError is errors.SequencesError, "error classes")
        _expect(package.__version__ == native.__version__, package.__version__)
    finally:
        sys.modules.clear()
        sys.modules.update(saved)
