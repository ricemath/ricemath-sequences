# Copyright (c) 2026 Kevin J. Rice
"""Given a fresh process, the import of the package keeps the GIL state."""

from __future__ import annotations

import asyncio
import os
import sys
import sysconfig
from pathlib import Path

import pyrmathsequences

from .test_replay import _expect

PROBE = Path(__file__).with_name("gil_probe.py")


def compare(before: str, after: str, *, free_threaded: bool) -> str:
    """Return an empty text when the pair is right, else the reason."""
    if free_threaded:
        return "" if (before, after) == ("False", "False") else f"GIL on: {before} {after}"
    return "" if before == after else f"GIL changed: {before} {after}"


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then a reason comes back."""
    _expect(compare("True", "True", free_threaded=False) == "", "same pair rejected")
    _expect(compare("False", "False", free_threaded=True) == "", "free pair rejected")
    _expect(compare("False", "True", free_threaded=False) != "", "changed pair accepted")
    _expect(compare("True", "True", free_threaded=True) != "", "locked pair on free Python")


def test_import_does_not_turn_the_gil_on() -> None:
    """Given a fresh process, when it imports the package, then the GIL state is the same."""
    folder = str(Path(pyrmathsequences.__file__).resolve().parent.parent)
    old = os.environ.get("PYTHONPATH")
    path = folder if not old else folder + os.pathsep + old

    async def run() -> tuple[int | None, bytes, bytes]:
        process = await asyncio.create_subprocess_exec(
            sys.executable,
            str(PROBE),
            env=os.environ | {"PYTHONPATH": path},
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
        )
        out, err = await process.communicate()
        return process.returncode, out, err

    status, out, err = asyncio.run(run())
    _expect(status == 0, err.decode())
    before, after = out.decode().split()
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    reason = compare(before, after, free_threaded=free)
    _expect(not reason, reason)
