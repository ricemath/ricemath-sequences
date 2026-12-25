# RiceMath.Sequences for .NET

Exact integer sequences over the RiceMath C library. Every result is exact; an overflow is a `SequencesException`.

## Install

The package is not on NuGet yet. Build it from the source. Use the .NET SDK and Rust:

```sh
git clone https://github.com/ricemath/ricemath-sequences
cd ricemath-sequences
cargo build --release -p ricemath-sequences-capi
dotnet build csharp/src/RiceMath.Sequences.csproj
dotnet add reference <path of the copy>/csharp/src/RiceMath.Sequences.csproj
```

Set the environment variable `RICEMATH_SEQUENCES_LIB` to the full path of the C library you built. The file is `libricemath_sequences_capi.so` on Linux, `libricemath_sequences_capi.dylib` on macOS and `ricemath_sequences_capi.dll` on Windows. It is in `target/release/`.

When the package is on NuGet, this command installs it:

```
dotnet add package RiceMath.Sequences
```

The package will carry the C library. Then you install no other library and set no variable.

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

## Functions not offered yet

The C library has the Motzkin, Schroeder, zigzag, Bernoulli and Genocchi numbers and the prime count. This package does not wrap them yet, because each one needs a caller work buffer of wide integers. Use the C library for them. The functions are: `rm_sequences_motzkin`, `rm_sequences_motzkin_u128`, `rm_sequences_schroeder_large`, `rm_sequences_schroeder_large_u128`, `rm_sequences_schroeder_small`, `rm_sequences_schroeder_small_u128`, `rm_sequences_zigzag`, `rm_sequences_zigzag_u128`, `rm_sequences_zigzag_work_len`, `rm_sequences_bernoulli`, `rm_sequences_genocchi`, `rm_sequences_prime_count`, `rm_sequences_prime_count_work_len`.
