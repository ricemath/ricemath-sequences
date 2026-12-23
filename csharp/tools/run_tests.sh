#!/usr/bin/env bash
# Run the built C# test program against the C library built by cargo. Run from the repository root.
set -euo pipefail
export RICEMATH_SEQUENCES_LIB="$PWD/target/release/libricemath_sequences_capi.so"
exec dotnet target/csharp/tests/RiceMath.Sequences.Tests.dll "$@"
