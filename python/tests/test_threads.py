# Copyright (c) 2026 Kevin J. Rice
"""Given native records, eight threads preserve serial results and error details."""

from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_sequences as rs

from .test_replay import (
    FUNCTIONS,
    Record,
    _encode,
    _expect,
    compare_call,
    decode_arguments,
    read_records,
)


TIME_LIMIT_SECONDS = 20


def _outcome(record: Record) -> tuple[object, ...]:
    function, _, codec = FUNCTIONS[record.name]
    try:
        value = function(*decode_arguments(record))
    except rs.SequencesError as error:
        return (type(error), error.status, error.name)
    return (type(value), _encode(value, codec))


def test_threads_equal_serial_bits_and_errors() -> None:
    """Given all R arguments, when eight threads repeat four times, then bits agree."""
    started = monotonic()
    records, count = read_records()
    _expect(len(records) == count and count > 0, "record count differs or is empty")
    _expect({record.name for record in records} == set(FUNCTIONS), "function coverage differs")
    serial = []
    for record in records:
        _expect(not compare_call(record), f"native mismatch: {record.name} case {record.case}")
        serial.append(_outcome(record))
    # The C library has no state; each call makes its own detail struct.
    # ctypes.CDLL releases the Python lock during the native call.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for _ in range(4):
            for record, expected, actual in zip(
                records,
                serial,
                pool.map(_outcome, records),
                strict=True,
            ):
                _expect(actual == expected, f"{record.name} case {record.case}")
    _expect(
        monotonic() - started < TIME_LIMIT_SECONDS,
        "serial and concurrent replay must finish within 20 s",
    )
