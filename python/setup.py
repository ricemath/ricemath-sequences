#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Build a platform wheel of pyrmsequences with the C library of ``capi/`` inside.

The metadata is in ``pyproject.toml``. This file adds the C library build only.
"""

from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path
from typing import TYPE_CHECKING

from setuptools import setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

if TYPE_CHECKING:
    from _typeshed import StrPath

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
STEM = "ricemath_sequences_capi"


def library_name() -> str:
    """Return the platform file name of the shared C library."""
    if sys.platform == "darwin":
        return f"lib{STEM}.dylib"
    if sys.platform == "win32":
        return f"{STEM}.dll"
    return f"lib{STEM}.so"


def release_folder() -> Path:
    """Return the cargo release folder, ``target/<triple>/release`` for a cross target."""
    triple = os.environ.get("CARGO_BUILD_TARGET")
    if triple:
        return ROOT / "target" / triple / "release"
    return ROOT / "target" / "release"


class BuildPyWithLibrary(build_py):
    """Build the C library with cargo and copy it into ``pyrmsequences/_lib/``."""

    def run(self) -> None:
        """Copy the Python files, then build and copy the C library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not on PATH; it builds the C library of capi/"
            raise RuntimeError(message)
        command: list[StrPath | bytes] = [
            cargo,
            "build",
            "--release",
            "--locked",
            "-p",
            "ricemath-sequences-capi",
        ]
        here = Path.cwd()
        os.chdir(ROOT)
        try:
            self.spawn(command)
        finally:
            os.chdir(here)
        source = release_folder() / library_name()
        if not source.is_file():
            message = f"cargo built no C library at {source}"
            raise RuntimeError(message)
        folder = Path(self.build_lib) / "pyrmsequences" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, folder / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel ``py3-none-<platform>``: any Python 3, one platform."""

    def finalize_options(self) -> None:
        """Mark the wheel impure when the distribution holds a native library."""
        super().finalize_options()
        self.root_is_pure = not self.distribution.has_ext_modules()

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and replace the Python and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution that holds a native library, so the wheel is not ``-any``."""

    def has_ext_modules(self) -> bool:
        """Report a native part."""
        return True


# Keep the build output in the cargo target folder, outside the source tree.
BUILD = ROOT / "target" / "python-build"

setup(
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
)
