# Copyright (c) 2026 Kevin J. Rice
"""The maturin wheel holds the pyo3 module and the ctypes layer, and the package uses pyo3.

The tests of the installed wheel need ``RICEMATH_SEQUENCES_WHEEL``: the gate sets it to
the wheel file when it runs this file with the Python of a fresh virtual environment.
"""

from __future__ import annotations

import os
import re
import sys
import tomllib
import zipfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
WHEEL_ENV = "RICEMATH_SEQUENCES_WHEEL"
NAME = "pyrmsequences._native_pyo3"
# The platforms of the wheels workflow before the move to maturin (cibuildwheel matrix).
PLATFORMS = {
    ("ubuntu-24.04", "x86_64"),
    ("ubuntu-24.04-arm", "aarch64"),
    ("macos-13", "x86_64"),
    ("macos-14", "aarch64"),
    ("windows-2022", "x64"),
}
CTYPES_LAYER = (
    "_native.py",
    "_functions.py",
    "_errors.py",
    "__init__.py",
    "__init__.pyi",
    "py.typed",
)


def _expect(condition: object, message: object = "") -> None:
    if not condition:
        raise AssertionError(message)


def _wheel() -> Path:
    path = os.environ.get(WHEEL_ENV)
    if not path:
        pytest.skip(
            f"{WHEEL_ENV} is not set: the gate wheel step runs this test on the installed wheel",
        )
    return Path(path)


def test_installed_wheel_uses_pyo3() -> None:
    """Given the installed wheel, when pyrmsequences is imported, then it uses _native_pyo3."""
    _wheel()
    import pyrmsequences  # noqa: PLC0415 - imported after the environment check

    backend = vars(pyrmsequences)["_backend"]
    _expect(backend is not None, "the package fell back to the ctypes layer")
    _expect(backend.__name__ == NAME, backend.__name__)
    _expect(sys.modules[NAME] is backend, "the backend is not the imported pyo3 module")
    module_file = Path(backend.__file__).resolve()
    _expect(module_file.is_relative_to(Path(sys.prefix).resolve()), module_file)
    _expect(not module_file.is_relative_to(ROOT / "python"), module_file)
    _expect(pyrmsequences.fibonacci(10) == 55, "fibonacci(10)")  # noqa: PLR2004 - F(10)
    _expect(pyrmsequences.SequencesError is backend.SequencesError, "error classes differ")


def test_pyproject_and_wheel_contents() -> None:
    """Given pyproject.toml: maturin backend, pyo3, abi3; the wheel holds both layers."""
    project = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    _expect(project["build-system"]["build-backend"] == "maturin", project["build-system"])
    maturin = project["tool"]["maturin"]
    _expect(maturin["bindings"] == "pyo3", maturin)
    _expect(maturin["module-name"] == NAME, maturin)
    crate = tomllib.loads((ROOT / "python" / maturin["manifest-path"]).read_text(encoding="utf-8"))
    features = crate["dependencies"]["pyo3"]["features"]
    _expect(any(feature.startswith("abi3") for feature in features), features)
    wheel = _wheel()
    _expect(
        re.fullmatch(r"pyrmsequences-0\.1\.0-cp311-abi3-[A-Za-z0-9_.]+\.whl", wheel.name),
        wheel.name,
    )
    with zipfile.ZipFile(wheel) as archive:
        names = set(archive.namelist())
    _expect(
        any(re.fullmatch(r"pyrmsequences/_native_pyo3\.(abi3\.so|pyd)", name) for name in names),
        names,
    )
    missing = [name for name in CTYPES_LAYER if f"pyrmsequences/{name}" not in names]
    _expect(not missing, f"ctypes layer files missing from the wheel: {missing}")


def test_wheels_workflow_no_publish_no_secret() -> None:
    """Given wheels.yml: maturin-action for the platforms, no publish step, no secret."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    _expect(
        re.search(r"uses: PyO3/maturin-action@[0-9a-f]{40} ", text),
        "no pinned maturin-action step",
    )
    _expect("cibuildwheel" not in text, "cibuildwheel is still used")
    pairs = set(re.findall(r"- os: (\S+)\n\s+target: (\S+)", text))
    _expect(pairs == PLATFORMS, pairs)
    _expect(
        re.search(r"manylinux: auto", text) and "musllinux_1_2" in text,
        "Linux needs manylinux and musllinux",
    )
    lowered = text.lower()
    for word in (
        "secrets",
        "pypi-publish",
        "twine",
        "command: publish",
        "maturin publish",
        "upload-release",
    ):
        _expect(word not in lowered, f"wheels.yml contains {word}")
    _expect(re.search(r"permissions:\n\s+contents: read\n", text), "permissions must be read-only")
