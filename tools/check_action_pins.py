"""Gate check of GitHub workflow action pins (standard library only).

Run as: python3 -I tools/check_action_pins.py.

A1 no workflow file under .github/workflows pins pypa/gh-action-pypi-publish at the commit
   aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b, which does not exist in that repository.
A2 every `uses: owner/repo@<ref>` line has a ref of exactly 40 lowercase hex characters
   (a full commit sha). Local actions (`uses: ./path`) and docker references are skipped.
The gate makes no network call. A fault prints `check_action_pins: <path>:<line>: <fault>`
and the check exits 1; otherwise it prints `action pins: ok, <N> uses lines`.
`--self-test` runs the check on temporary trees: a correct file passes; the bad pin, a short
sha and a tag ref each fail.
"""

from __future__ import annotations

import pathlib
import re
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
BAD_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*-?\s*uses:\s*([^\s#]+)")
SHA = re.compile(r"[0-9a-f]{40}")


def check_tree(root: pathlib.Path) -> tuple[list[str], int]:
    """Return (faults, number of uses lines) for the workflow files under root."""
    faults: list[str] = []
    count = 0
    files = sorted((root / ".github" / "workflows").glob("*.y*ml"))
    for path in files:
        rel = path.relative_to(root).as_posix()
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
            if BAD_PIN in line:
                faults.append(f"{rel}:{number}: pins {BAD_PIN}, a commit that does not exist")
            match = USES.match(line)
            if not match:
                continue
            target = match.group(1).strip("'\"")
            if target.startswith(("./", "docker://")) or "@" not in target:
                continue
            count += 1
            ref = target.rsplit("@", 1)[1]
            if not SHA.fullmatch(ref):
                faults.append(f"{rel}:{number}: ref '{ref}' is not a 40-character lowercase sha")
    return faults, count


def write_tree(root: pathlib.Path, text: str) -> None:
    """Write one workflow file with the given text under root."""
    folder = root / ".github" / "workflows"
    folder.mkdir(parents=True)
    (folder / "wheels.yml").write_text(text, encoding="utf-8")


def self_test() -> int:
    """Check the three self-test cases; return 0 when all behave as specified."""
    good = "jobs:\n  p:\n    steps:\n      - uses: actions/checkout@" + "a" * 40 + " # v4\n"
    cases = [
        ("correct file", good, False),
        ("bad pin", good + f"      - uses: {BAD_PIN}\n", True),
        ("short sha", good.replace("a" * 40, "a" * 12), True),
        ("tag ref", good.replace("a" * 40, "v4"), True),
    ]
    status = 0
    for name, text, must_fail in cases:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            write_tree(root, text)
            faults, _ = check_tree(root)
        if bool(faults) != must_fail:
            sys.stdout.write(f"check_action_pins: self-test '{name}' gave {faults}\n")
            status = 1
    if status == 0:
        sys.stdout.write("check_action_pins: self-test ok, 4 cases\n")
    return status


def main() -> int:
    """Run the self-test when asked, else check the repository's workflow files."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    faults, count = check_tree(ROOT)
    for fault in faults:
        sys.stdout.write(f"check_action_pins: {fault}\n")
    if faults:
        return 1
    sys.stdout.write(f"action pins: ok, {count} uses lines\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
