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

## Named numbers

`Sequences` has the Motzkin, Schroeder, zigzag, Bernoulli and Genocchi numbers: `Motzkin`, `SchroederLarge`, `SchroederSmall`, `Zigzag` (each with a `U128` form that returns a `UInt128`, except `Zigzag` which has `ZigzagU128`), `ZigzagWorkLen`, `Bernoulli` and `Genocchi`. The methods make the work buffer for you. `Bernoulli` returns a tuple of a numerator (`Int128`) and a denominator (`UInt128`). A result that does not fit throws `SequencesException` with the kind `Overflow`.

## Functions not offered yet

The C library has the prime count. This package does not wrap it yet, because it needs a caller work buffer. Use the C library for it: `rm_sequences_prime_count`, `rm_sequences_prime_count_work_len`.
