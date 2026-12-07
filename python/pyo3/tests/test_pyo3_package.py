# Copyright (c) 2026 Kevin J. Rice
"""Given the manifests, the pyo3 package pins pyo3 and stays out of the root workspace."""

from __future__ import annotations

import json
import shutil
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PACKAGE = ROOT / "python" / "pyo3"


def _cargo() -> str:
    cargo = shutil.which("cargo")
    assert cargo is not None, "cargo is not on PATH"
    return cargo


def test_manifest_pins_pyo3_abi3() -> None:
    """Given python/pyo3/Cargo.toml, then a cdylib pins pyo3 exactly with abi3-py311."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    assert manifest["lib"]["name"] == "_native_pyo3"
    assert manifest["dependencies"]["ricemath-sequences"] == {"path": "../.."}
    pyo3 = manifest["dependencies"]["pyo3"]
    version = pyo3["version"]
    assert version.startswith("=")
    assert all(part.isdigit() for part in version[1:].split(".")), version
    assert len(version[1:].split(".")) == 3, version
    assert set(pyo3["features"]) == {"abi3-py311", "extension-module"}
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text(encoding="utf-8"))
    locked = [p["version"] for p in lock["package"] if p["name"] == "pyo3"]
    assert locked == [version[1:]]


def test_root_workspace_excludes_pyo3() -> None:
    """Given the root Cargo.toml, when cargo metadata runs, then no member is in python/pyo3."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert root["workspace"]["exclude"] == ["python/pyo3"]
    assert root["workspace"]["members"] == ["capi", "wasm"]
    run = subprocess.run(  # noqa: S603 - fixed arguments, cargo from PATH
        [_cargo(), "metadata", "--offline", "--locked", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=50,
    )
    metadata = json.loads(run.stdout)
    members = {
        Path(p["manifest_path"]).resolve()
        for p in metadata["packages"]
        if p["id"] in metadata["workspace_members"]
    }
    assert members
    assert all(PACKAGE not in path.parents for path in members), members
