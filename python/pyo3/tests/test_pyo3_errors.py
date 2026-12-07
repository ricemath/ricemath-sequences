# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes exception classes, the pyo3 module has equal classes and statuses."""

from __future__ import annotations

import importlib.machinery
import importlib.util
import inspect
import os
import sys
from pathlib import Path
from types import ModuleType

import pytest

from pyrmsequences import _errors
from pyrmsequences._native import Detail

ENV = "RICEMATH_SEQUENCES_PYO3"
ROOT = Path(__file__).resolve().parents[3]
DEFAULT = ROOT / "target" / "pyo3" / "release" / "lib_native_pyo3.so"
NAME = "pyrmsequences._native_pyo3"


def _load() -> ModuleType:
    """Load the built extension module from RICEMATH_SEQUENCES_PYO3 or target/pyo3."""
    if NAME in sys.modules:
        return sys.modules[NAME]
    path = os.environ.get(ENV) or str(DEFAULT)
    loader = importlib.machinery.ExtensionFileLoader(NAME, path)
    spec = importlib.util.spec_from_file_location(NAME, path, loader=loader)
    assert spec is not None, f"no module spec for {path}"
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    sys.modules[NAME] = module
    return module


def _ctypes_classes() -> dict[str, type[BaseException]]:
    """Return the exception classes that python/pyrmsequences/_errors.py defines."""
    return {
        name: value
        for name, value in vars(_errors).items()
        if inspect.isclass(value)
        and issubclass(value, BaseException)
        and value.__module__ == _errors.__name__
    }


def _base_names(cls: type) -> list[str]:
    """Name each base: the bare name of a library class, the qualified name of a builtin."""
    return [
        base.__name__ if base.__module__ == cls.__module__ else f"{base.__module__}.{base.__name__}"
        for base in cls.__bases__
    ]


def _fields(error: BaseException) -> dict[str, object]:
    """Return the instance fields and the message of an exception."""
    return {**vars(error), "message": str(error)}


def _ctypes_error(code: int, field: bytes, reason: bytes) -> BaseException:
    """Return the exception that the ctypes layer raises for a status and detail."""
    with pytest.raises(_errors.SequencesError) as caught:
        _errors.check(code, Detail(code=code, field=field, reason=reason))
    return caught.value


def _pyo3_error(call: object, *arguments: object) -> BaseException:
    """Return the exception that one pyo3 test hook raises."""
    native = _load()
    assert callable(call)
    with pytest.raises(native.SequencesError) as caught:
        call(*arguments)
    return caught.value


def test_error_classes_match_ctypes() -> None:
    """Given each ctypes class, when the module is imported, then an equal class exists."""
    native = _load()
    classes = _ctypes_classes()
    assert len(classes) == 7, sorted(classes)
    for name, ctypes_class in classes.items():
        pyo3_class = getattr(native, name)
        assert inspect.isclass(pyo3_class), name
        assert pyo3_class.__module__ == NAME, name
        assert _base_names(pyo3_class) == _base_names(ctypes_class), name
        assert pyo3_class.__mro__[-3:] == ctypes_class.__mro__[-3:], name
        assert pyo3_class.__doc__ == ctypes_class.__doc__, name
    for kind, ctypes_class in _errors._CLASSES.items():  # noqa: SLF001 - status table under test
        error = _pyo3_error(native._raise_status, kind, "n", "r")  # noqa: SLF001 - test hook
        assert type(error).__name__ == ctypes_class.__name__, kind
        assert error.kind == kind
        ctypes_error = _ctypes_error(kind, b"n", b"r")
        assert set(vars(error)) == set(vars(ctypes_error)), kind


@pytest.mark.parametrize("kind", [1, 2, 3, 4, 5, 6, 7, 0x7F])
@pytest.mark.parametrize("position", [None, 0, 3])
def test_status_maps_to_same_class(kind: int, position: int | None) -> None:
    """Given a C status, when pyo3 raises it, then class, status and message equal ctypes."""
    native = _load()
    code = kind if position is None else (position + 1) * 256 + kind
    field, reason = "argument_name_" + "x" * 40, "reason é " + "y" * 200
    error = _pyo3_error(native._raise_status, code, field, reason)  # noqa: SLF001 - test hook
    ctypes_error = _ctypes_error(code, field.encode()[:31], reason.encode()[:127])
    assert type(error).__name__ == type(ctypes_error).__name__
    assert _fields(error) == _fields(ctypes_error)


@pytest.mark.parametrize(
    ("variant", "params", "kind", "position"),
    [
        ("invalid_input", [], 1, None),
        ("invalid_input", [["a"], ["k", "n"]], 1, 1),
        ("invalid_input", [["a"]], 1, None),
        ("overflow", [["n"]], 2, None),
        ("no_value", [], 3, None),
    ],
)
def test_core_error_maps_to_same_class(
    variant: str, params: list[list[str]], kind: int, position: int | None
) -> None:
    """Given a core Rust error, when pyo3 raises it, then it equals the ctypes exception."""
    native = _load()
    error = _pyo3_error(native._raise_core_error, variant, params)  # noqa: SLF001 - test hook
    assert error.kind == kind
    assert error.position == position
    ctypes_class = _errors._CLASSES[kind]  # noqa: SLF001 - status table under test
    assert all(isinstance(error, b) for b in ctypes_class.__mro__ if b.__module__ == "builtins")
    ctypes_error = _ctypes_error(error.status, error.name.encode(), error.reason.encode())
    assert type(error).__name__ == type(ctypes_error).__name__
    assert _fields(error) == _fields(ctypes_error)


def test_unknown_variant_is_refused() -> None:
    """Given an unknown variant name, when the hook runs, then it raises ValueError."""
    native = _load()
    with pytest.raises(ValueError, match="unknown variant"):
        native._raise_core_error("other", [])  # noqa: SLF001 - test hook
