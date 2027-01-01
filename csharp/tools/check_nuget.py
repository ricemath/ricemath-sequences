"""Check .github/workflows/nuget.yml and the csproj version against Cargo.toml.

Usage: python3 -I csharp/tools/check_nuget.py Cargo.toml .github/workflows/nuget.yml
Rules: the workflow has no publish job, no secret and no permission above contents: read;
every `uses:` is pinned to a full commit id and names no workflow of another repository; the csproj version equals the Cargo.toml version.
"""

import pathlib
import re
import sys


def first_group(pattern: str, text: str, flags: int = 0) -> str:
    """Return group 1 of the first match, or exit when there is none."""
    found = re.search(pattern, text, flags)
    if found is None:
        sys.exit(f"pattern not found: {pattern}")
    return found.group(1)


def check_versions(cargo: str) -> str:
    """Return the Cargo.toml version after checking the csproj version equals it."""
    cargo_text = pathlib.Path(cargo).read_text(encoding="utf-8")
    version = first_group(r'^version = "([^"]+)"', cargo_text, re.MULTILINE)
    proj = pathlib.Path("csharp/src/RiceMath.Sequences.csproj").read_text(encoding="utf-8")
    got = first_group(r"<Version>([^<]+)</Version>", proj)
    if got != version:
        sys.exit(f"csproj version {got} differs from Cargo.toml {version}")
    return version


def check_uses(text: str) -> None:
    """Exit when a uses line names a workflow or is not pinned to a commit id."""
    for line in text.splitlines():
        m = re.match(r"\s*-?\s*uses:\s*(\S+)", line)
        if not m:
            continue
        ref = m.group(1)
        if ".github/workflows/" in ref or ref.startswith(("./", "ricemath/")):
            sys.exit(f"uses names a workflow of a repository: {line.strip()}")
        if not re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", ref):
            sys.exit(f"action is not pinned to a full commit id: {line.strip()}")


def check_publish(text: str) -> None:
    """Exit when the workflow publishes, holds a secret, or lacks the package artifact."""
    if "tags: ['v*']" not in text:
        sys.exit("the trigger does not name the v* tag")
    if len(re.findall(r"^\s+tags:", text, re.MULTILINE)) != 1:
        sys.exit("more than one tag trigger")
    if re.search(r"^  publish:", text, re.MULTILINE):
        sys.exit("the workflow has a publish job")
    markers = ("nuget push", "environment:", "secrets.", "NUGET_API_KEY")
    if any(marker in text for marker in markers):
        sys.exit("the workflow publishes or names a secret")
    if re.search(r"^\s+[\w-]+: write$", text, re.MULTILINE):
        sys.exit("a permission above contents: read")
    if "name: nuget-package" not in text:
        sys.exit("the artifact nuget-package is not uploaded")
    if "csharp/pack.sh" not in text:
        sys.exit("the package is not replayed on each platform")


def main(cargo: str, workflow: str) -> None:
    """Run every check and print the version."""
    version = check_versions(cargo)
    text = pathlib.Path(workflow).read_text(encoding="utf-8")
    check_uses(text)
    check_publish(text)
    print("nuget.yml ok, version", version)


main(sys.argv[1], sys.argv[2])
