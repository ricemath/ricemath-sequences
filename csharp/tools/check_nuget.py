"""Check .github/workflows/nuget.yml and the csproj version against Cargo.toml.

Usage: python3 -I csharp/tools/check_nuget.py Cargo.toml .github/workflows/nuget.yml
Rules: only a v* tag publishes; every `uses:` is pinned to a full commit id and names no
workflow of another repository; the csproj version equals the Cargo.toml version.
"""

import re
import sys


def main(cargo: str, workflow: str) -> None:
    cargo_text = open(cargo, encoding="utf-8").read()
    version = re.search(r'^version = "([^"]+)"', cargo_text, re.M).group(1)
    proj = open("csharp/src/RiceMath.Sequences.csproj", encoding="utf-8").read()
    got = re.search(r"<Version>([^<]+)</Version>", proj).group(1)
    if got != version:
        sys.exit(f"csproj version {got} differs from Cargo.toml {version}")
    text = open(workflow, encoding="utf-8").read()
    for line in text.splitlines():
        m = re.match(r"\s*-?\s*uses:\s*(\S+)", line)
        if not m:
            continue
        ref = m.group(1)
        if ".github/workflows/" in ref or ref.startswith("./") or ref.startswith("ricemath/"):
            sys.exit(f"uses names a workflow of a repository: {line.strip()}")
        if not re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", ref):
            sys.exit(f"action is not pinned to a full commit id: {line.strip()}")
    if "tags: ['v*']" not in text:
        sys.exit("the trigger does not name the v* tag")
    if len(re.findall(r"^\s+tags:", text, re.M)) != 1:
        sys.exit("more than one tag trigger")
    publish = text.split("\n  publish:\n", 1)[1]
    if "startsWith(github.ref, 'refs/tags/v')" not in publish.split("steps:", 1)[0]:
        sys.exit("the publish job does not require a v* tag")
    if "environment: nuget" not in publish:
        sys.exit("the publish job does not use the environment nuget")
    if "nuget push" in text.split("\n  publish:\n", 1)[0]:
        sys.exit("a job other than publish pushes")
    print("nuget.yml ok, version", version)


main(sys.argv[1], sys.argv[2])
