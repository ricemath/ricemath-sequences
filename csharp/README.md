# RiceMath.Sequences for .NET

Exact integer sequences over the RiceMath C library. Every result is exact; an overflow is a `SequencesException`.

## Install

```
dotnet add package RiceMath.Sequences
```

The package carries the C library. You install no other library and set no variable.

## Platforms

The package has the C library in `runtimes/<rid>/native/` for these platforms:

| Runtime id | Platform |
| --- | --- |
| `linux-x64` | Linux, x86-64 |
| `linux-arm64` | Linux, ARM64 |
| `osx-x64` | macOS, Intel |
| `osx-arm64` | macOS, Apple silicon |
| `win-x64` | Windows, x86-64 |

Not built: `win-arm64`. The workflow `c-release.yml` builds no Windows ARM64 library, so the package has none. On that platform build the C library yourself and set the variable `RICEMATH_SEQUENCES_LIB` to the full path of the file.

## Build from source

The gate packs the package for this platform into `target/nuget/` and runs the replay against it. The workflow `.github/workflows/nuget.yml` builds all platforms, runs the replay on each, and publishes on a `v*` tag.

rm_sequences_error_kind is not wrapped. placeholder
