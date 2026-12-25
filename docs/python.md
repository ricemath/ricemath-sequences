# Python

## Status

`python/pyrmathsequences/` provides all 38 sequence functions. The package is built
with maturin as abi3 platform wheels named `pyrmathsequences`. The wheel uses the
compiled pyo3 module `pyrmathsequences._native_pyo3` (crate `python/pyo3/`); the
ctypes layer over the C library is in the wheel too, and the package uses it only
when the pyo3 module is not importable, for example from this checkout. The
development tests use plain pytest, and the gate checks formatting and lint with ruff.

## Install

Run this command:

```sh
pip install pyrmathsequences
```

Then import the package:

```python
import pyrmathsequences
```

The package needs CPython 3.11 or later.
`.github/workflows/wheels.yml` builds wheels with maturin-action for these platforms:

- Linux (manylinux and musllinux), x86_64 and aarch64
- macOS, x86_64 and arm64
- Windows, x64

### Build from source

You need a Rust toolchain and maturin.
Run these commands from the checkout root:

```sh
maturin build --release --locked --manifest-path python/pyo3/Cargo.toml --out target/wheels
pip install target/wheels/pyrmathsequences-*.whl
```

### Wheel contents

The wheel is `cp311-abi3-<platform>`.
It holds the compiled module `pyrmathsequences/_native_pyo3.abi3.so` (`.pyd` on Windows).
`import pyrmathsequences` uses this module.
The wheel also holds the Python files of the ctypes layer.
The wheel does not hold the C library.
The ctypes layer is a fallback.
It searches `RICEMATH_SEQUENCES_LIB` first.
Then it searches `_lib/` next to the package, and then `target/release/` of the checkout.

`python/pyproject.toml` sets the maturin build with these values:

- `bindings = "pyo3"`
- `module-name = "pyrmathsequences._native_pyo3"`
- `manifest-path = "pyo3/Cargo.toml"`

`python/pyo3/Cargo.toml` pins pyo3 with the `abi3-py311` feature.

`tools/gate.sh` builds the wheel with this command:
`maturin build --release --offline --locked --manifest-path python/pyo3/Cargo.toml`.
It installs the wheel in a new virtual environment.
It checks that the package uses `pyrmathsequences._native_pyo3` from that environment.
Then it replays the fixtures through the package.

## Call overhead: ctypes and pyo3

A ctypes call converts each argument and result in Python code and goes through
the generic `ctypes` foreign-function call; a pyo3 call converts them in compiled
code. For the small integer functions of this library the call overhead is most of
the time of a call, so the pyo3 module is about 8 times faster per call. Measured
on one x86_64 Linux box with CPython 3.14 (best of 5 runs of 200 000 calls,
release builds):

| Call                     | ctypes layer | pyo3 module |
|--------------------------|--------------|-------------|
| `fibonacci(10)`          | 9.9 µs       | 1.3 µs      |
| `primes_into(100)`       | 41.4 µs      | 5.0 µs      |

The results are equal; only the time differs. The numbers are for orientation,
not a benchmark guarantee.

## Why ctypes

The standard library's `ctypes` calls the existing C ABI without a Python
extension module or another runtime dependency. The wrapper contains no sequence
formulas. It declares C argument and result types, owns the memory for each call,
and converts exact integers and error details into Python objects.

## Setup

From the checkout root, build the shared C library for the same architecture as
Python and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-sequences-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the package importable from the checkout. Import loads
`target/release/libricemath_sequences_capi.so` on Linux,
`target/release/libricemath_sequences_capi.dylib` on macOS, or
`target/release/ricemath_sequences_capi.dll` on Windows. An explicit path selects
a library elsewhere; it does not replace the need to put the package on Python's
import path:

```sh
PYTHONPATH=python RICEMATH_SEQUENCES_LIB=/absolute/path/libricemath_sequences_capi.so \
  python3 python/examples/example.py
```

Set `RICEMATH_SEQUENCES_LIB` before importing. A missing file raises
`LibraryNotFoundError`; an incompatible library can raise an OS loader error.
The [C library document](c-api.md) describes the ABI and native build requirements.

## API

Import with `import pyrmathsequences as rs`. All numbers are dimensionless.
The table lists every public export in `__all__`. Arguments shown as `out` and
`work` are nonnegative buffer lengths, not Python output buffers. The wrapper
allocates private buffers for the call and returns fresh lists; it accepts
integer sequences for sequence inputs. Input order follows the C ABI, with its
pointer/length pairs represented by one sequence or length argument.

| Python function | C function | Python result |
|---|---|---|
| `totient` | `rm_sequences_totient` | `int` (u64) |
| `mobius` | `rm_sequences_mobius` | `int` (i8) |
| `divisor_count` | `rm_sequences_divisor_count` | `int` (u64) |
| `divisor_sigma` | `rm_sequences_divisor_sigma` | `int` (u64) |
| `omega` | `rm_sequences_omega` | `int` (u32) |
| `big_omega` | `rm_sequences_big_omega` | `int` (u32) |
| `binomial` | `rm_sequences_binomial` | `int` (u64) |
| `catalan` | `rm_sequences_catalan` | `int` (u64) |
| `bell` | `rm_sequences_bell` | `int` (u64) |
| `stirling2` | `rm_sequences_stirling2` | `int` (u64) |
| `stirling1` | `rm_sequences_stirling1` | `int` (u64) |
| `factorial` | `rm_sequences_factorial` | `int` (u64) |
| `double_factorial` | `rm_sequences_double_factorial` | `int` (u64) |
| `subfactorial` | `rm_sequences_subfactorial` | `int` (u64) |
| `polygonal` | `rm_sequences_polygonal` | `int` (u64) |
| `pyramidal` | `rm_sequences_pyramidal` | `int` (u64) |
| `polygonal_index` | `rm_sequences_polygonal_index` | `int` (u64) or `None` |
| `fibonacci` | `rm_sequences_fibonacci` | `int` (u64) |
| `lucas` | `rm_sequences_lucas` | `int` (u64) |
| `fibonacci_into` | `rm_sequences_fibonacci_into` | `list[int]` (u64) |
| `fibonacci_index` | `rm_sequences_fibonacci_index` | `int` (u32) or `None`; input is u128 |
| `partitions_into` | `rm_sequences_partitions_into` | `list[int]` (u64) |
| `distinct_partitions_into` | `rm_sequences_distinct_partitions_into` | `list[int]` (u64) |
| `is_prime` | `rm_sequences_is_prime` | `bool` |
| `is_prime_u128` | `rm_sequences_is_prime_u128` | `int` (0 composite, 1 prime, 2 probable prime) |
| `factor` | `rm_sequences_factor` | `list` of `(prime, exponent)` |
| `factor_u128` | `rm_sequences_factor_u128` | `tuple` `(pairs, rest)` |
| `radical` | `rm_sequences_radical` | `int` |
| `abc_quality` | `rm_sequences_abc_quality` | `float` |
| `next_prime` | `rm_sequences_next_prime` | `int` (u64) |
| `prev_prime` | `rm_sequences_prev_prime` | `int` (u64) |
| `primes_into` | `rm_sequences_primes_into` | `list[int]` (u64) |
| `nth_prime` | `rm_sequences_nth_prime` | `int` (u64) |
| `binomial_transform` | `rm_sequences_binomial_transform` | `list[int]` (i128) |
| `inverse_binomial_transform` | `rm_sequences_inverse_binomial_transform` | `list[int]` (i128) |
| `mobius_transform` | `rm_sequences_mobius_transform` | `list[int]` (i128) |
| `inverse_mobius_transform` | `rm_sequences_inverse_mobius_transform` | `list[int]` (i128) |
| `euler_transform` | `rm_sequences_euler_transform` | `list[int]` (i128) |
| `inverse_euler_transform` | `rm_sequences_inverse_euler_transform` | `list[int]` (i128) |
| `berlekamp_massey` | `rm_sequences_berlekamp_massey` | `list[int]` (u64 coefficients) |
| `linear_recurrence_nth` | `rm_sequences_linear_recurrence_nth` | `int` (i128) |
| `linear_recurrence_nth_mod` | `rm_sequences_linear_recurrence_nth_mod` | `int` (u64) |
| `guess_linear_recurrence` | `rm_sequences_guess_linear_recurrence` | `list[int]` (i128 coefficients) or `None` |

Prefix functions take a length, for example `rs.fibonacci_into(12)`.
Transforms take an input sequence and output length; Euler transforms also take
a work length. For example, `rs.binomial_transform([1, 1, 1], 3)` returns three
transformed terms. Berlekamp-Massey takes `(seq, p, out, work)` and returns just
the recurrence coefficients. Guessing takes `(seq, out, work)` and returns
coefficients or `None`. Exact recurrence evaluation takes
`(coeffs, init, n, work)`; modular evaluation takes `(coeffs, init, n, p, work)`.
See the [type signatures](../python/pyrmathsequences/__init__.pyi) for every
parameter name and the [C buffer rules](c-api.md) for required lengths.
Membership and guessing use `None` for absence, which is a successful call.

| Other public export | Meaning or C counterpart |
|---|---|
| `__version__` | `str` from `rm_sequences_version` |
| `LibraryNotFoundError` | `OSError` subclass raised when the shared library file is missing |
| `SequencesError` | Base exception for a nonzero C status |
| `InvalidInputError` | Kind 1, domain or buffer-length error; also a `ValueError` |
| `SequencesOverflowError` | Kind 2, result or required intermediate does not fit; also an `ArithmeticError` |
| `NoValueError` | Kind 3, no value supplied by the core; also an `ArithmeticError` |
| `NullPointerError` | Kind 4, null pointer; also a `ValueError` |
| `PanicError` | Kind 5, caught internal panic |
| `UnknownError` | Kind 6, unknown core error variant |

Each `SequencesError` carries the fields below, copied from that call's detail
structure before it goes out of scope. `rm_sequences_error_kind` and
`rm_sequences_error_kind_name` supply the kind and its text. They are used
internally, rather than exported as Python functions.

| Field | Type and meaning |
|---|---|
| `status` | `int`, full C status, including any parameter position |
| `kind` | `int`, low eight status bits |
| `kind_name` | `str`, C kind name such as `invalid_input` |
| `name` | `str`, C detail field (argument name), empty when unspecified |
| `reason` | `str`, C diagnostic reason |
| `position` | `int` or `None`, zero-based C parameter position, including pointer/length pairs |
| `set` | `int`, detail validity bitmask |
| `expected`, `found`, `index` | `int` or `None`, present only when the corresponding validity bit is set |
| `expected_value`, `found_value` | `float` or `None`, optional C diagnostic fields, not sequence results |

Before a native call, Python argument binding can raise `TypeError`; conversion
of an integer outside its fixed-width input type raises `OverflowError`. Native
errors use the subclasses above. Python's arbitrary precision does not enlarge
the C result type: generic unsigned functions use u64, while transforms and
exact recurrences use i128. Checked overflow follows the Rust core's stated
rules, including required intermediate calculations.

## Threads

The C library has no mutable call state. Each Python call makes its own detail
structure, input storage, output storage and scratch storage. `ctypes.CDLL`
releases the Python lock during the native call. Independent calls can therefore
run from multiple threads; callers should avoid mutating input sequences while
a call is copying them.

`python/tests/test_threads.py` uses `ThreadPoolExecutor(max_workers=8)` to run
every native R-record argument set four times. It compares exact encoded result
bits and Python result types with a serial run, and compares exception classes,
`status` and `name` on failures. Serial calls are also checked against the native
records. The test requires the combined serial and concurrent work to finish
within 20 seconds; it makes no throughput claim.

## Equal bits

`python/tests/test_replay.py` reads the R lines of the file selected by
`RICEMATH_SEQUENCES_RESULTS`. The gate produces this file using the native
`fixture_results` example in `wasm/`. Every result word, full status and detail
field is compared exactly. The arguments and expected results originate in the
generated definition fixtures, without hand-written reference values or numeric
tolerances. Signed 128-bit results use their two's-complement words; optional
results and list lengths retain the native record encoding.

To run the Python checks from the checkout root after building the C library:

```sh
mkdir -p target/python
nice -n 10 cargo run --offline --locked -j 2 --quiet \
  -p ricemath-sequences-wasm --example fixture_results > target/python/fixture_results.tsv
RICEMATH_SEQUENCES_RESULTS="$PWD/target/python/fixture_results.tsv" \
  python3 -m pytest -q -p no:cacheprovider -o pythonpath=python python/tests
```

The full project check is `nice -n 10 tools/gate.sh`.

## Example

[The example](../python/examples/example.py) imports only the package and `sys`,
uses `sys.stdout.write`, and prints the same lines and formats as
[the C example](../capi/examples/example.c). The `.15g` formatting is suitable
for these small values; retain integer formatting for large exact results.
`python/tests/test_example.py` runs it in a subprocess and requires its output
to equal this nonempty block and the C document's block. It also checks the
required sections and every name in `__all__` against the API tables.

<!-- expected output of python/examples/example.py -->
```text
fibonacci(10) = 55
binomial(10, 3) = 120
factorial(6) = 720
totient(36) = 12
next_prime(100) = 101
totient(0): code=257 kind=1 name=invalid_input position=0 field=n reason=must be positive
```
