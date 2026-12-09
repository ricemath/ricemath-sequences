# Copyright (c) 2026 Kevin J. Rice
"""Given the PyPI readme and metadata, verify their checked public contract."""

from __future__ import annotations

import re
import runpy
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING

from .test_replay import _expect

if TYPE_CHECKING:
    import pytest

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")
DESCRIPTION_LIMIT = 120


def test_example_prints_the_documented_output(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Given the first Python block, when run, then it prints the block after it."""
    code, following = README.split("```python\n", 1)[1].split("```\n", 1)
    expected = following.split("```text\n", 1)[1].split("```", 1)[0]
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    runpy.run_path(str(script))
    _expect(expected.strip(), "expected output block must not be empty")
    _expect(capsys.readouterr().out == expected, "README example output differs")


def test_readme_sections_links_and_forbidden_text() -> None:
    """Given the readme, then sections are in order, links are absolute, text is clean."""
    _expect(README.startswith("# pyrmathsequences\n"), "wrong first line")
    sections = [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    _expect(re.findall(r"^## (.+)$", README, re.MULTILINE) == sections, "wrong sections")
    _expect("pip install pyrmathsequences\n" in README, "missing pip command")
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    _expect(links, "expected links")
    for inline, reference in links:
        _expect((inline or reference).startswith("https://"), "link is not absolute")
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        _expect(text not in README, f"forbidden text: {text}")


def test_pyproject_readme_and_urls() -> None:
    """Given pyproject.toml, then it names the readme file and the project links."""
    text = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    _expect('\nreadme = "README.md"\n' in text, "wrong readme setting")
    project = tomllib.loads(text)["project"]
    _expect(len(project["description"]) <= DESCRIPTION_LIMIT, "description is too long")
    base = "https://github.com/ricemath/ricemath-sequences"
    urls = {
        "Homepage": base,
        "Documentation": f"{base}/blob/main/docs/python.md",
        "Repository": base,
        "Issues": f"{base}/issues",
        "Install": f"{base}/blob/main/docs/python-install.md",
        "Wheels": f"{base}/blob/main/docs/python-wheels.md",
        "Python notes": f"{base}/blob/main/docs/python-notes.md",
        "Changelog": f"{base}/blob/main/CHANGELOG.md",
    }
    _expect(project["urls"] == urls, "wrong project links")


def test_python_document_install_section() -> None:
    """Given the Python document, then Install has the pip command and a source build."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    install = document.split("\n## Install\n", 1)[1].split("\n## ", 1)[0]
    _expect("pip install pyrmathsequences\n" in install, "missing pip command")
    _expect("### Build from source\n" in install, "missing source build")
    _expect("maturin build --release" in install, "missing maturin command")
    _expect("publishes nothing" not in " ".join(document.split()), "stale publication text")
