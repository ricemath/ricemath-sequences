#!/usr/bin/env bash
# Build and run the C# replay against the NuGet package in a local folder.
# Run from the repository root. Usage: replay_package.sh <package-dir> <work-dir>
# The only package source is the folder. The library variable is not set.
set -euo pipefail
pkgdir="$(cd "$1" && pwd)"
work="$2"
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
rm -rf "$work"
mkdir -p "$work"
work="$(cd "$work" && pwd)"
export NUGET_PACKAGES="$work/cache"
dotnet build csharp/tests -c Release --nologo -o "$work/tests" \
  "-p:PackageVersion=$version" "-p:RestoreSources=$pkgdir" "-p:BaseIntermediateOutputPath=$work/obj/"
exec env -u RICEMATH_SEQUENCES_LIB dotnet "$work/tests/RiceMath.Sequences.Tests.dll"
