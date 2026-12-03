# Copyright (c) 2026 Kevin J. Rice
"""Given the Python example and API document, verify their checked public contract."""

from __future__ import annotations

import asyncio
import os
import sys
from pathlib import Path

import ricemath_sequences as rs

from .test_replay import _expect

ROOT = Path(__file__).resolve().parents[2]


def _expected_output(document: str, example: str) -> str:
    marker = f"<!-- expected output of {example} -->\n"
    _expect(document.count(marker) == 1, "expected exactly one output marker")
    _, following = document.split(marker)
    opening, body = following.split("```text\n", 1)
    _expect(not opening.strip(), "text block must follow marker")
    output, _ = body.split("```", 1)
    _expect(output.strip(), "expected output block must not be empty")
    return output


def test_example_matches_python_and_c_documentation() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = _expected_output(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    _expect(expected == _expected_output(c_document, "capi/examples/example.c"), "C block differs")
    environment = os.environ | {"PYTHONPATH": str(ROOT / "python")}

    async def run() -> tuple[int | None, bytes, bytes]:
        process = await asyncio.create_subprocess_exec(
            sys.executable,
            str(ROOT / "python/examples/example.py"),
            cwd=ROOT,
            env=environment,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
        )
        stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=10)
        return process.returncode, stdout, stderr

    code, stdout, stderr = asyncio.run(run())
    _expect(code == 0, stderr.decode("utf-8"))
    _expect(stdout.decode("utf-8") == expected, "example output differs")
    _expect(not stderr, "example wrote to stderr")


def test_document_sections_and_all_public_names() -> None:
    """Given the Python document, then required sections and all exports are present."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        _expect(f"\n## {section}\n" in document, f"missing section: {section}")
    api = document.split("\n## API\n", 1)[1].split("\n## Threads\n", 1)[0]
    for name in vars(rs)["__all__"]:
        _expect(f"| `{name}` |" in api, f"missing API table entry: {name}")
