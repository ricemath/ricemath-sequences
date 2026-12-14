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
MIN_KEYWORDS = 3
PUBLIC_COUNT = 38
FIELDS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")


def test_every_example_prints_the_block_after_it(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Given each Python block with a text block after it, when run, then it prints that text."""
    pattern = r"```python\n((?:(?!```).)*)```\n\n[^\n]*\n\n```text\n(.*?)```"
    pairs = re.findall(pattern, README, re.DOTALL)
    _expect(len(pairs) >= PUBLIC_COUNT + 3, "too few examples")
    for number, (code, expected) in enumerate(pairs):
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(code, encoding="utf-8")
        _expect(expected.strip() != "", "expected output block must not be empty")
        capsys.readouterr()
        runpy.run_path(str(script))
        _expect(capsys.readouterr().out == expected, f"README example {number} output differs")


def test_each_public_function_has_a_full_section() -> None:
    """Given the type stubs, then each public function has a section with every field."""
    stubs = (ROOT / "python/pyrmathsequences/__init__.pyi").read_text(encoding="utf-8")
    names = re.findall(r"^def (\w+)\(", stubs, re.MULTILINE)
    _expect(len(names) == PUBLIC_COUNT, "unexpected public function count")
    for name in names:
        section = README.split(f"\n### `{name}`\n", 1)[1].split("\n## ", 1)[0]
        section = section.split("\n### ", 1)[0]
        for field in FIELDS:
            _expect(f"**{field}:**" in section, f"{name}: missing {field}")
        _expect(f"- **Call:** `{name}(" in section, f"{name}: missing call line")
        _expect(f"](#{name})" in README, f"{name}: missing index link")


def test_readme_sections_links_and_forbidden_text() -> None:
    """Given the readme, then sections are in order, links are absolute, text is clean."""
    _expect(README.startswith("# pyrmathsequences\n"), "wrong first line")
    sections = [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    _expect(re.findall(r"^## (.+)$", README, re.MULTILINE) == sections, "wrong sections")
    _expect("pip install pyrmathsequences\n" in README, "missing pip command")
    _expect(README.rstrip().endswith("<!-- user-page -->"), "missing user-page line")
    _expect("justanyone.com" in README, "missing footer")
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    _expect(links, "expected links")
    for inline, reference in links:
        _expect((inline or reference).startswith(("https://", "#")), "link is not absolute")
    for text in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        _expect(text not in README.split("## Release notes")[0], f"forbidden text: {text}")


def test_pyproject_readme_and_urls() -> None:
    """Given pyproject.toml, then it names the readme file and the project links."""
    text = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    _expect('\nreadme = "README.md"\n' in text, "wrong readme setting")
    project = tomllib.loads(text)["project"]
    _expect(len(project["description"]) <= DESCRIPTION_LIMIT, "description is too long")
    _expect(len(project["keywords"]) >= MIN_KEYWORDS, "too few keywords")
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
