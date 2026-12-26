# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table by one factory."""

from __future__ import annotations

import ctypes
import inspect
import operator
import struct
from typing import TYPE_CHECKING, Any

from ._errors import check
from ._native import LIB, PROTOTYPES, U128, Detail

if TYPE_CHECKING:
    from collections.abc import Callable

# Byte size and signedness of each element type.
_TYPES = {
    "u32": (4, False),
    "u64": (8, False),
    "i8": (1, True),
    "i32": (4, True),
    "f64": (8, False),
    "i128": (16, True),
    "u128": (16, False),
    "usize": (ctypes.sizeof(ctypes.c_size_t), False),
}
# Public functions: name and parameter names, in C order of the inputs.
_TABLE = {
    "totient": ("n",),
    "mobius": ("n",),
    "divisor_count": ("n",),
    "divisor_sigma": ("k", "n"),
    "omega": ("n",),
    "big_omega": ("n",),
    "berlekamp_massey": ("seq", "p", "out", "work"),
    "binomial": ("n", "k"),
    "catalan": ("n",),
    "bell": ("n",),
    "stirling2": ("n", "k"),
    "stirling1": ("n", "k"),
    "factorial": ("n",),
    "double_factorial": ("n",),
    "subfactorial": ("n",),
    "polygonal": ("s", "n"),
    "pyramidal": ("s", "n"),
    "polygonal_index": ("s", "x"),
    "euler_transform": ("a", "out", "work"),
    "inverse_euler_transform": ("b", "out", "work"),
    "fibonacci": ("n",),
    "lucas": ("n",),
    "fibonacci_into": ("out",),
    "fibonacci_index": ("x",),
    "guess_linear_recurrence": ("seq", "out", "work"),
    "linear_recurrence_nth": ("coeffs", "init", "n", "work"),
    "linear_recurrence_nth_mod": ("coeffs", "init", "n", "p", "work"),
    "partitions_into": ("out",),
    "distinct_partitions_into": ("out",),
    "is_prime": ("n",),
    "is_prime_u128": ("n",),
    "radical": ("n",),
    "abc_quality": ("a", "b", "c"),
    "next_prime": ("n",),
    "prev_prime": ("n",),
    "primes_into": ("out",),
    "nth_prime": ("n",),
    "binomial_transform": ("a", "out"),
    "inverse_binomial_transform": ("a", "out"),
    "mobius_transform": ("a", "out"),
    "inverse_mobius_transform": ("a", "out"),
}


def _encode(value: int, kind: str) -> bytes:
    size, signed = _TYPES[kind]
    return operator.index(value).to_bytes(size, "little", signed=signed)


class _Buffer:
    """Zeroed memory aligned to 16 bytes, holding ``count`` integers of one type."""

    def __init__(self, count: int, kind: str) -> None:
        self.kind = kind
        self.count = count
        self._raw = ctypes.create_string_buffer(count * _TYPES[kind][0] + 16)
        self.address = (ctypes.addressof(self._raw) + 15) & ~15

    def fill(self, values: list[int]) -> None:
        data = b"".join(_encode(v, self.kind) for v in values)
        ctypes.memmove(self.address, data, len(data))

    def ints(self) -> list[int]:
        size, signed = _TYPES[self.kind]
        data = ctypes.string_at(self.address, self.count * size)
        return [
            int.from_bytes(data[i : i + size], "little", signed=signed)
            for i in range(0, len(data), size)
        ]


def _result(
    name: str,
    kinds: tuple[str, ...],
    slots: list[_Buffer],
    buffers: list[_Buffer],
    length: int | None,
) -> object:
    """Build the return value from the output slots and buffers of one call."""
    if "found" in kinds and not slots[-1].ints()[0]:
        return None
    if "written" in kinds:
        return buffers[0].ints()[: slots[0].ints()[0]] if buffers else slots[0].ints()[0]
    if slots:
        value = slots[0].ints()[0]
        if name == "abc_quality":
            return struct.unpack("<d", value.to_bytes(8, "little"))[0]
        return bool(value) if name == "is_prime" else value
    return buffers[0].ints()[:length]


def _make(name: str, params: tuple[str, ...]) -> Callable[..., object]:
    kinds = PROTOTYPES[name]
    function = getattr(LIB, f"rm_sequences_{name}")
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params],
    )

    def call(*args: object, **kwargs: object) -> object:
        values = iter(signature.bind(*args, **kwargs).arguments.values())
        cargs: list[Any] = []
        slots: list[_Buffer] = []
        buffers: list[_Buffer] = []
        inputs: list[_Buffer] = []
        length = 0
        has_seq = False
        for kind in kinds:
            head, _, tail = kind.partition(":")
            if head in {"u32", "u64"}:
                cargs.append(int.from_bytes(_encode(next(values), head), "little"))
            elif head == "u128":
                cargs.append(U128.from_buffer_copy(_encode(next(values), head)))
            elif head == "seq":
                items = list(next(values))
                length = length or len(items)
                has_seq = True
                buffer = _Buffer(len(items), tail)
                buffer.fill(items)
                inputs.append(buffer)  # keep the memory alive until the C call returns
                cargs += [buffer.address, len(items)]
            elif head == "buf":
                count = int.from_bytes(_encode(next(values), "usize"), "little")
                buffers.append(_Buffer(count, tail))
                cargs += [buffers[-1].address, count]
            else:
                slots.append(_Buffer(1, {"found": "i32", "written": "usize"}.get(head, tail)))
                cargs.append(slots[-1].address)
        detail = Detail()
        check(function(*cargs, ctypes.addressof(detail)), detail)
        return _result(name, kinds, slots, buffers, length if has_seq else None)

    doc = f"Call ``rm_sequences_{name}``; raise ``SequencesError`` on a C error."
    for attribute, value in (
        ("__name__", name),
        ("__qualname__", name),
        ("__doc__", doc),
        ("__signature__", signature),
    ):
        setattr(call, attribute, value)
    return call


# Make each public function from the table once, at import.
globals().update({name: _make(name, params) for name, params in _TABLE.items()})


def factor(n: int) -> list[tuple[int, int]]:
    """Return the prime factors of ``n`` as ``(prime, exponent)`` pairs, smallest first."""
    primes = (ctypes.c_uint64 * 16)()
    exponents = (ctypes.c_uint32 * 16)()
    written = ctypes.c_size_t(0)
    detail = Detail()
    code = LIB.rm_sequences_factor(
        int.from_bytes(_encode(n, "u64"), "little"),
        ctypes.addressof(primes),
        ctypes.addressof(exponents),
        16,
        ctypes.addressof(written),
        ctypes.addressof(detail),
    )
    check(code, detail)
    return [(primes[i], exponents[i]) for i in range(written.value)]


def factor_u128(n: int, max_steps: int) -> tuple[list[tuple[int, int]], int]:
    """Return ``(pairs, rest)``: the primes found within ``max_steps`` and the unsplit part."""
    primes = (U128 * 40)()
    exponents = (ctypes.c_uint32 * 40)()
    written = ctypes.c_size_t(0)
    rest = U128()
    detail = Detail()
    code = LIB.rm_sequences_factor_u128(
        U128.from_buffer_copy(_encode(n, "u128")),
        int.from_bytes(_encode(max_steps, "u64"), "little"),
        ctypes.addressof(primes),
        ctypes.addressof(exponents),
        40,
        ctypes.addressof(written),
        ctypes.addressof(rest),
        ctypes.addressof(detail),
    )
    check(code, detail)
    pairs = [((primes[i].hi << 64) | primes[i].lo, exponents[i]) for i in range(written.value)]
    return pairs, (rest.hi << 64) | rest.lo
