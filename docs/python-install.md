# Install pyrmathsequences

## Install with pip

Run this command:

```sh
pip install pyrmathsequences
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
A wheel has the tag `cp311-abi3-<platform>`.
One abi3 wheel serves CPython 3.11 and later versions.
The package has no runtime dependency.
See [the wheel notes](python-wheels.md) for the platforms.

## Use a virtual environment

On Linux and macOS, run these commands:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathsequences
```

On Windows, run these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathsequences
```

## Check the installation

Run this code:

```python
import pyrmathsequences as rs

print(rs.fibonacci(10))
```

The code prints `55`.

## Build from source

Do this procedure when no wheel matches your platform.

You need these tools:

- Python 3.11 or later.
- Rust from the `stable` channel, which `rust-toolchain.toml` selects. The minimum version is 1.85.
- maturin, version 1.8 or later and less than 2.
- A checkout of the repository.

Run these commands from the checkout root.
The first command downloads the Rust dependencies.
The second command is the build command of `tools/gate.sh`.

```sh
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
maturin build --quiet --release --offline --locked -i python3 --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --out target/wheels
pip install target/wheels/pyrmathsequences-*.whl
```

On Windows, use the commands in [the Python document](python.md).

## Use a C library that you built

The installed wheel uses its compiled pyo3 module.
It does not need a C library.
The package uses the ctypes layer only when it cannot import the pyo3 module.
This occurs, for example, when you import the package from a checkout.

On Linux or macOS, build the C library and start Python from the checkout root:

```sh
cargo build --locked --release -p ricemath-sequences-capi
PYTHONPATH=python python3
```

The variable `RICEMATH_SEQUENCES_LIB` gives the path of the library file.
Set it before you import the package.
Without the variable, the package searches `_lib/` next to the package.
Then it searches `target/release/` of the checkout.

If the package finds no library, the import raises `LibraryNotFoundError`.
This class is a subclass of `OSError`.
The message has this form:

```text
library not found: RICEMATH_SEQUENCES_LIB=None; wheel <path>; default <path>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathsequences
```
