#!/usr/bin/env bash
# Pack the NuGet package. Run from the repository root.
# Usage: pack.sh <staging-dir> <out-dir>
# The staging dir holds one folder per runtime id: <rid>/native/<C library file>.
# Checks that the package has the licence, readme and repository fields and the version of Cargo.toml.
set -euo pipefail
staging="$1"
out="$2"
mkdir -p "$out"
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
nosource="$PWD/target/csharp/nosource"
mkdir -p "$nosource"
dotnet pack csharp/src/RiceMath.Sequences.csproj -c Release --nologo -o "$out" \
  "-p:RestoreSources=$nosource" "-p:NativeStaging=$(cd "$staging" && pwd)"
python3 -I - "$out/RiceMath.Sequences.$version.nupkg" "$version" <<'PY'
import re
import sys
import zipfile

path, version = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(path) as z:
    names = z.namelist()
    nuspec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode("utf-8")
want = [
    r"<id>RiceMath\.Sequences</id>",
    r"<version>" + re.escape(version) + r"</version>",
    r"<license type=\"expression\">MIT OR Apache-2\.0</license>",
    r"<readme>README\.md</readme>",
    r"<repository [^>]*url=\"https://github\.com/ricemath/ricemath-sequences\"",
    r"<projectUrl>https://ricemath\.com/?</projectUrl>",
]
for pattern in want:
    if not re.search(pattern, nuspec):
        sys.exit("package metadata lacks " + pattern)
if "<dependency " in nuspec:
    sys.exit("package has a dependency")
if "README.md" not in names:
    sys.exit("package has no README.md")
if not any(re.match(r"runtimes/[a-z0-9-]+/native/.+", n) for n in names):
    sys.exit("package has no native library")
if not any(n.endswith(".xml") and n.startswith("lib/") for n in names):
    sys.exit("package has no XML documentation")
print("package ok:", path)
PY
