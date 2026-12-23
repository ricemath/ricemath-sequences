# pyrmathsequences wheels

## Platforms

The workflow `.github/workflows/wheels.yml` builds these wheels.
Each wheel has the Python tag `cp311` and the ABI tag `abi3`.

| Operating system | CPU | Wheel platform tag | Build machine | ABI |
|---|---|---|---|---|
| Linux with glibc | x86_64 | `manylinux` | `ubuntu-24.04` | abi3 |
| Linux with glibc | i686 | `manylinux` | `ubuntu-24.04` | abi3 |
| Linux with musl | x86_64 | `musllinux_1_2` | `ubuntu-24.04` | abi3 |
| Linux with glibc | aarch64 | `manylinux` | `ubuntu-24.04-arm` | abi3 |
| Linux with musl | aarch64 | `musllinux_1_2` | `ubuntu-24.04-arm` | abi3 |
| macOS | x86_64 | `macosx` | `macos-15-intel` | abi3 |
| macOS | arm64 | `macosx` | `macos-15` | abi3 |
| Windows | x64 | `win_amd64` | `windows-2025` | abi3 |
| Windows | arm64 | `win_arm64` | `windows-11-arm` | abi3 |

The Linux wheels build in the `manylinux2014` and `musllinux_1_2` images.
The macOS wheels set a minimum macOS version: 10.12 for x86_64 and 11.0 for arm64.
The `musllinux_1_2` wheels are for musl 1.2.

The workflow replays the test fixtures through each wheel.

## Contents of a wheel

A wheel holds these parts:

- The compiled pyo3 module `pyrmathsequences/_native_pyo3.abi3.so` (`.pyd` on Windows).
- The Python files of the package, which include the ctypes layer.
- The type marker `py.typed`.
- The type stub `__init__.pyi`.

A wheel does not hold the C library.
The ctypes layer needs a C library that you build.
See [the install guide](python-install.md).

## Runtime dependencies

A wheel has no runtime dependency.

## Source distribution

The workflow builds wheels only.
It does not build a source distribution.
To build from source, use a checkout of the repository.

## How a release is made

The workflow starts on a tag `v*`.
You can also start it by hand.
It keeps the wheels as workflow artifacts.
The workflow has no publish step and uses no secret.
A person uploads the wheels to PyPI by hand.
