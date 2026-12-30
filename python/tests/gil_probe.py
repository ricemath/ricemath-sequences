# Copyright (c) 2026 Kevin J. Rice
"""Print the GIL state before and after the import of the package, one fresh process."""

from __future__ import annotations

import importlib
import sys


def gil_state() -> bool | None:
    """Return True when the GIL is on, or None when this Python cannot tell."""
    check = getattr(sys, "_is_gil_enabled", None)
    return check() if check else None


def main() -> None:
    """Print the two values, `before after`."""
    before = gil_state()
    importlib.import_module("pyrmathsequences")
    sys.stdout.write(f"{before} {gil_state()}\n")


if __name__ == "__main__":
    main()
