# Copyright (c) 2026 Kevin J. Rice
"""Given the documents of the PyPI sidebar, verify their checked public contract."""

from __future__ import annotations

import re
import runpy
import tomllib
from pathlib import Path

import pytest

from .test_replay import _expect

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
BASE = "https://github.com/ricemath/ricemath-sequences/blob/main"


def _read(name: str) -> str:
    return (ROOT / "docs" / name).read_text(encoding="utf-8")


@pytest.mark.parametrize("name", NAMES)
def test_document_title_links_and_forbidden_text(name: str) -> None:
    """Given a document, then it has a title, its relative links exist and its text is clean."""
    text = _read(name)
    _expect(text.startswith("# "), "no title")
    for target in re.findall(r"\]\(([^)\s]+)\)", text):
        if not target.startswith(("https://", "#")):
            _expect((ROOT / "docs" / target.partition("#")[0]).is_file(), target)
    for forbidden in ("factory-progress", "dev-0", "owner", "path/to/"):
        _expect(forbidden not in text, f"forbidden text: {forbidden}")


def test_urls_and_readme_links() -> None:
    """Given pyproject.toml and the readme, then both link the documents on the main branch."""
    text = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    urls = tomllib.loads(text)["project"]["urls"]
    readme = (ROOT / "python/README.md").read_text(encoding="utf-8")
    for key, name in zip(("Install", "Wheels", "Python notes"), NAMES, strict=True):
        _expect(urls[key] == f"{BASE}/docs/{name}", key)
        _expect(f"]({urls[key]})" in readme, f"readme does not link {name}")
    _expect(urls["Changelog"] == f"{BASE}/CHANGELOG.md", "Changelog")


@pytest.mark.parametrize("name", ["python-install.md", "python-notes.md"])
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Given each Python block not marked '# not run', when it runs, then no error occurs."""
    blocks = re.findall(r"^```python\n(.*?)^```$", _read(name), re.MULTILINE | re.DOTALL)
    _expect(blocks, "no Python block")
    for number, code in enumerate(blocks):
        if code.startswith("# not run\n"):
            continue
        script = tmp_path / f"block_{number}.py"
        script.write_text(code, encoding="utf-8")
        runpy.run_path(str(script))


def test_wheel_table_lists_every_workflow_build() -> None:
    """Given the wheels workflow, then the table has one row for each matrix entry."""
    workflow = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    builds = re.findall(r"\{ name: (\S+)-(\S+), os: (\S+), ", workflow)
    rows = [line for line in _read("python-wheels.md").splitlines() if line.endswith("| abi3 |")]
    _expect(builds and len(rows) == len(builds), f"builds: {builds}, rows: {rows}")
    for system, cpu, runner in builds:
        musl = system == "musllinux"
        found = [
            r
            for r in rows
            if f"`{runner}`" in r and f"| {cpu} |" in r and ("musllinux" in r) == musl
        ]
        _expect(len(found) == 1, f"no single row for {system} {cpu} {runner}")
