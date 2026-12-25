# Copyright (c) 2026 Kevin J. Rice
"""Given the manifests, the pyo3 package pins pyo3 and stays out of the root workspace."""

from __future__ import annotations

import asyncio
import json
import shutil
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PACKAGE = ROOT / "python" / "pyo3"
VERSION_PARTS = 3


# Public math functions of the package; each releases the GIL.
PUBLIC_FUNCTIONS = 38
# fill and transform each call allow_threads(module, ...).
GIL_RELEASE_HELPERS = 2


def _expect(condition: object, message: object = "") -> None:
    if not condition:
        raise AssertionError(message)


def _cargo() -> str:
    cargo = shutil.which("cargo")
    _expect(cargo is not None, "cargo is not on PATH")
    return str(cargo)


def test_manifest_pins_pyo3_abi3() -> None:
    """Given python/pyo3/Cargo.toml, then a cdylib pins pyo3 exactly with abi3-py311."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    _expect(manifest["lib"]["crate-type"] == ["cdylib"], manifest["lib"])
    _expect(manifest["lib"]["name"] == "_native_pyo3", manifest["lib"])
    _expect(manifest["dependencies"]["ricemath-sequences"] == {"path": "../.."}, "path dependency")
    pyo3 = manifest["dependencies"]["pyo3"]
    version = pyo3["version"]
    parts = version.removeprefix("=").split(".")
    _expect(version.startswith("="), version)
    _expect(len(parts) == VERSION_PARTS and all(p.isdigit() for p in parts), version)
    _expect(pyo3["features"] == ["extension-module"], pyo3)
    _expect(manifest["features"]["abi3"] == ["pyo3/abi3-py311"], manifest["features"])
    _expect(manifest["features"]["default"] == ["abi3"], manifest["features"])
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    _expect(manifest["workspace"]["lints"] == root["workspace"]["lints"], "lint tables differ")
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text(encoding="utf-8"))
    locked = [p["version"] for p in lock["package"] if p["name"] == "pyo3"]
    _expect(locked == [version.removeprefix("=")], locked)


def test_no_numpy_no_unsafe_allow_threads() -> None:
    """Given Cargo.toml and src, no numpy, no unsafe, and each math function drops the GIL."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    _expect("numpy" not in manifest["dependencies"], manifest["dependencies"])
    source = (PACKAGE / "src" / "lib.rs").read_text(encoding="utf-8")
    _expect("unsafe" not in source, "src/lib.rs contains unsafe")
    helper = "".join(source.split("fn allow_threads", 1)[-1].split())
    _expect(".py().detach(" in helper, "allow_threads")
    scalars = source.count("\nscalar!(")
    _expect(scalars > 0 and "allow_threads(module, $params" in source, "scalar macro")
    blocks = source.split("#[pyfunction]")[1:]
    hooks = ("fn raise_core_error", "fn raise_status", "fn init_error", "fn $name")
    math = [b for b in blocks if not any(h in b.split("{", 1)[0] for h in hooks)]
    _expect(len(math) + scalars == PUBLIC_FUNCTIONS, (len(math), scalars))
    for block in math:
        head = block.split("{", 1)[0]
        body = block.split("\n}\n", 1)[0]
        _expect(any(f in body for f in ("allow_threads(", "fill(", "transform(")), head)
    _expect(
        source.count("allow_threads(module") >= GIL_RELEASE_HELPERS,
        "fill and transform release the GIL",
    )


def test_root_workspace_excludes_pyo3() -> None:
    """Given the root Cargo.toml, when cargo metadata runs, then no member is in python/pyo3."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    _expect(root["workspace"]["exclude"] == ["python/pyo3"], root["workspace"])
    _expect(root["workspace"]["members"] == ["capi", "wasm"], root["workspace"])

    async def run() -> tuple[int | None, bytes, bytes]:
        process = await asyncio.create_subprocess_exec(
            _cargo(),
            *("metadata", "--offline", "--locked", "--no-deps", "--format-version", "1"),
            cwd=ROOT,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
        )
        stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=50)
        return process.returncode, stdout, stderr

    code, stdout, stderr = asyncio.run(run())
    _expect(code == 0, stderr)
    metadata = json.loads(stdout)
    members = {
        Path(p["manifest_path"]).resolve()
        for p in metadata["packages"]
        if p["id"] in metadata["workspace_members"]
    }
    _expect(members, "no workspace member")
    _expect(all(PACKAGE not in path.parents for path in members), members)
