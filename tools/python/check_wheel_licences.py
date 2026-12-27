"""Check that each wheel in a folder carries the licence files of the repository root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

For each *.whl in FOLDER, the wheel must hold one *.dist-info/licenses/<name> for each of
LICENSE-MIT, LICENSE-APACHE and NOTICE, equal to the root file. Line ends are compared as LF,
because Windows can change them. Exits 1 at the first wheel that fails.
"""

import sys
import zipfile
from pathlib import Path

NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normal(data: bytes) -> bytes:
    """Return the bytes with every line end written as LF."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def licence_member(member: str, name: str) -> bool:
    """Return True when member ends in <distribution>.dist-info/licenses/<name>."""
    # The last three parts of the member path must be exactly these.
    parts = member.split("/")
    return (
        len(parts) >= 3
        and parts[-3].endswith(".dist-info")
        and parts[-2] == "licenses"
        and parts[-1] == name
    )


def faults(wheel_path: Path, root: Path) -> list[str]:
    """Return one line per licence file that is missing, repeated or different from the root."""
    found = []
    with zipfile.ZipFile(wheel_path) as wheel:
        names = wheel.namelist()
        for name in NAMES:
            members = [m for m in names if licence_member(m, name)]
            if len(members) != 1:
                found.append(f"{name}: {len(members)} copies in {Path(wheel_path).name}")
                continue
            if normal(wheel.read(members[0])) != normal((root / name).read_bytes()):
                found.append(f"{name}: differs from the root file in {Path(wheel_path).name}")
    return found


def main(argv: list[str]) -> int:
    """Check every wheel in FOLDER and return the process exit code."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    root = Path(__file__).resolve().parents[2]
    folder = Path(argv[1])
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: no .whl in {folder}", file=sys.stderr)
        return 1
    for wheel in wheels:
        problems = faults(wheel, root)
        if problems:
            for problem in problems:
                print(f"check_wheel_licences: {problem}", file=sys.stderr)
            return 1
        print(f"wheel carries the licence files: {wheel.name}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
