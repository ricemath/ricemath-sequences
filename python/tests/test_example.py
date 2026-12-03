# Copyright (c) 2026 Kevin J. Rice
"""Given the Python example and API document, verify their checked public contract."""

from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

import ricemath_sequences as rs

ROOT = Path(__file__).resolve().parents[2]


def _expected_output(document: str, example: str) -> str:
    marker = f"<!-- expected output of {example} -->\n"
    assert document.count(marker) == 1
    _, following = document.split(marker)
    opening, body = following.split("```text\n", 1)
    assert not opening.strip()
    output, _ = body.split("```", 1)
    assert output.strip(), "expected output block must not be empty"
    return output


def test_example_matches_python_and_c_documentation() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = _expected_output(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    assert expected == _expected_output(c_document, "capi/examples/example.c")
    environment = dict(os.environ, PYTHONPATH=str(ROOT / "python"))
    completed = subprocess.run(
        [sys.executable, str(ROOT / "python/examples/example.py")],
        cwd=ROOT, env=environment, capture_output=True, text=True, check=True, timeout=10,
    )
    assert completed.stdout == expected
    assert completed.stderr == ""


def test_document_sections_and_all_public_names() -> None:
    """Given the Python document, then required sections and all exports are present."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"\n## {section}\n" in document
    api = document.split("\n## API\n", 1)[1].split("\n## Threads\n", 1)[0]
    for name in rs.__all__:
        assert f"| `{name}` |" in api, f"missing API table entry: {name}"
