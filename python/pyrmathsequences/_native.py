# Copyright (c) 2026 Kevin J. Rice
"""Loader and ctypes declarations for the C library built by ``capi/``."""

from __future__ import annotations

import ctypes
import importlib.util
import os
import sys
from pathlib import Path

from . import LibraryNotFoundError  # defined once in the package __init__

ENV = "RICEMATH_SEQUENCES_LIB"
ROOT = Path(__file__).resolve().parents[2]


class Detail(ctypes.Structure):
    """Mirror of ``RmSequencesErrorDetail``; every call makes its own."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


class U128(ctypes.Structure):
    """Two 64-bit words of a ``rm_sequences_u128`` passed by value."""

    _fields_ = (("lo", ctypes.c_uint64), ("hi", ctypes.c_uint64))


# C argument kinds in C order, without the final detail pointer: u32, u64 and u128 are
# values; seq:T is a const pointer and a length; buf:T a caller buffer and its length;
# out:T a scalar output; found and written are the flag and the count outputs.
PROTOTYPES: dict[str, tuple[str, ...]] = {
    "totient": ("u64", "out:u64"),
    "mobius": ("u64", "out:i8"),
    "divisor_count": ("u64", "out:u64"),
    "divisor_sigma": ("u32", "u64", "out:u64"),
    "omega": ("u64", "out:u32"),
    "big_omega": ("u64", "out:u32"),
    "binomial": ("u64", "u64", "out:u64"),
    "catalan": ("u32", "out:u64"),
    "bell": ("u32", "out:u64"),
    "stirling2": ("u32", "u32", "out:u64"),
    "stirling1": ("u32", "u32", "out:u64"),
    "berlekamp_massey": ("seq:u64", "u64", "buf:u64", "buf:u64", "written"),
    "factorial": ("u32", "out:u64"),
    "double_factorial": ("u32", "out:u64"),
    "subfactorial": ("u32", "out:u64"),
    "polygonal": ("u32", "u64", "out:u64"),
    "pyramidal": ("u32", "u64", "out:u64"),
    "polygonal_index": ("u32", "u64", "out:u64", "found"),
    "euler_transform": ("seq:i128", "buf:i128", "buf:i128"),
    "inverse_euler_transform": ("seq:i128", "buf:i128", "buf:i128"),
    "fibonacci": ("u32", "out:u64"),
    "lucas": ("u32", "out:u64"),
    "fibonacci_into": ("buf:u64",),
    "fibonacci_index": ("u128", "out:u32", "found"),
    "guess_linear_recurrence": ("seq:i128", "buf:i128", "buf:u64", "written", "found"),
    "linear_recurrence_nth": ("seq:i128", "seq:i128", "u64", "buf:i128", "out:i128"),
    "linear_recurrence_nth_mod": ("seq:u64", "seq:u64", "u64", "u64", "buf:u64", "out:u64"),
    "partitions_into": ("buf:u64",),
    "distinct_partitions_into": ("buf:u64",),
    "primes_into": ("buf:u64",),
    "is_prime": ("u64", "out:i32"),
    "is_prime_u128": ("u128", "out:i32"),
    "radical": ("u64", "out:u64"),
    "abc_quality": ("u64", "u64", "u64", "out:f64"),
    "next_prime": ("u64", "out:u64"),
    "prev_prime": ("u64", "out:u64"),
    "nth_prime": ("u32", "out:u64"),
    "binomial_transform": ("seq:i128", "buf:i128"),
    "inverse_binomial_transform": ("seq:i128", "buf:i128"),
    "mobius_transform": ("seq:i128", "buf:i128"),
    "inverse_mobius_transform": ("seq:i128", "buf:i128"),
}
# The fixed functions: argument types and result type.
FIXED = {
    "error_kind": ([ctypes.c_int32], ctypes.c_int32),
    "error_kind_name": ([ctypes.c_int32], ctypes.c_char_p),
    "version": ([], ctypes.c_char_p),
}
_POINTER = ctypes.c_void_p
_LENGTH = ctypes.c_size_t
_ARGUMENT_TYPES: dict[str, list[type]] = {
    "u32": [ctypes.c_uint32],
    "u64": [ctypes.c_uint64],
    "u128": [U128],
    "seq": [_POINTER, _LENGTH],
    "buf": [_POINTER, _LENGTH],
    "out": [_POINTER],
    "found": [_POINTER],
    "written": [_POINTER],
}


def _library_name() -> str:
    stem = "ricemath_sequences_capi"
    if sys.platform == "darwin":
        return f"lib{stem}.dylib"
    if sys.platform == "win32":
        return f"{stem}.dll"
    return f"lib{stem}.so"


def _module_file() -> Path | None:
    """Return the file of the pyo3 module, found without an import, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    if spec is None or spec.origin is None:
        return None
    return Path(spec.origin)


def find() -> Path:
    """Return the file of the C library.

    Returns:
        The first file found: the environment variable, ``_lib/``, the target folder, the
        file of the pyo3 module.

    Raises:
        LibraryNotFoundError: The library is at none of the searched places.

    """
    bundled = Path(__file__).resolve().parent / "_lib" / _library_name()
    default = ROOT / "target" / "release" / _library_name()
    given = os.environ.get(ENV)
    module = _module_file()
    if given:
        path = Path(given)
    elif bundled.is_file():
        path = bundled
    elif default.is_file():
        path = default
    elif module is not None:
        path = module
    else:
        path = default
    if not path.is_file():
        message = (
            f"C library not found: {ENV}={given!r}; wheel {bundled}; default {default}; "
            f"pyo3 module file {module}"
        )
        raise LibraryNotFoundError(message)
    return path


def load() -> ctypes.CDLL:
    """Load the C library and declare every function.

    Returns:
        The loaded library.

    Raises:
        LibraryNotFoundError: The library is at none of the searched places.

    """
    path = find()
    lib = ctypes.CDLL(str(path))
    for name, kinds in PROTOTYPES.items():
        function = getattr(lib, f"rm_sequences_{name}")
        types = [t for kind in kinds for t in _ARGUMENT_TYPES[kind.partition(":")[0]]]
        function.argtypes = [*types, _POINTER]
        function.restype = ctypes.c_int32
    lib.rm_sequences_factor.argtypes = [
        ctypes.c_uint64,
        _POINTER,
        _POINTER,
        _LENGTH,
        _POINTER,
        _POINTER,
    ]
    lib.rm_sequences_factor.restype = ctypes.c_int32
    lib.rm_sequences_factor_u128.argtypes = [
        U128,
        ctypes.c_uint64,
        _POINTER,
        _POINTER,
        _LENGTH,
        _POINTER,
        _POINTER,
        _POINTER,
    ]
    lib.rm_sequences_factor_u128.restype = ctypes.c_int32
    for name, (argtypes, restype) in FIXED.items():
        function = getattr(lib, f"rm_sequences_{name}")
        function.argtypes = argtypes
        function.restype = restype
    return lib


LIB = load()
