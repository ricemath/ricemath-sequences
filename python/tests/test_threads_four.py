# Copyright (c) 2026 Kevin J. Rice
"""Given the replay rows, four threads give the same bits as one thread; the GIL state holds."""

from __future__ import annotations

import asyncio
import os
import sys
from concurrent.futures import ThreadPoolExecutor

from .test_replay import FUNCTIONS, _expect, compare_call, read_records
from .test_threads import _outcome

THREADS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given all replay rows, when 4 threads run them, then each result equals the serial one."""
    records, count = read_records()
    _expect(len(records) == count and count > 0, "record count differs or is empty")
    _expect({record.name for record in records} == set(FUNCTIONS), "function coverage differs")
    serial = []
    for record in records:
        _expect(not compare_call(record), f"native mismatch: {record.name} case {record.case}")
        serial.append(_outcome(record))
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        actual = list(pool.map(_outcome, records))
    for record, expected, got in zip(records, serial, actual, strict=True):
        _expect(got == expected, f"{record.name} case {record.case}")


def test_import_keeps_the_gil_state() -> None:
    """Given a GIL that is off before the import, when the package loads, then it stays off."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathsequences\n"
        "after = check() if check else None\n"
        "assert before is None or before is not False or after is False, (before, after)\n"
    )

    async def run() -> tuple[int | None, bytes]:
        process = await asyncio.create_subprocess_exec(
            sys.executable,
            "-c",
            code,
            env={**os.environ, "PYTHONPATH": os.pathsep.join(sys.path)},
            stderr=asyncio.subprocess.PIPE,
        )
        _, stderr = await process.communicate()
        return process.returncode, stderr

    status, stderr = asyncio.run(run())
    _expect(status == 0, stderr.decode())
