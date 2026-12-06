# MATLAB and Octave

## Status

The MATLAB/Octave functions are not published. They expose all 38 sequence
functions through the C library and one MEX gateway, with a version helper.
The local Octave binary package is `ricemath-sequences`, licensed
MIT OR Apache-2.0. It contains the prebuilt gateway for the host architecture;
build it again for another platform or Octave ABI.

## Build with Octave

Use Octave 8 or later, `mkoctfile`, a C99 compiler with native `__int128`,
Python 3 (standard library, for the generated function list), and Rust/Cargo.
Run these Linux commands from the checkout root. The static C library is linked
into the MEX file; no separate shared library is needed at runtime.

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-sequences-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sequences_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sequences_mex.mex
```

In Octave, from the same root, use the checkout directly:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
ricemath.sequences.fibonacci(10)
```

Or build and install a local package:

```matlab
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_sequences_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-sequences');
ricemath.sequences.fibonacci(10)
pkg('unload', 'ricemath-sequences');
pkg('uninstall', '-local', 'ricemath-sequences');
```

Use a fresh Octave session for the installed package if the checkout is already
on the path. `build_pkg(out_dir, mex_file)` returns the absolute tarball path.
The output directory's parent must exist, and its resolved path must be outside
the checkout. All staging and archive writes stay under that output directory;
staging is removed on return. The archive is
`ricemath-sequences-<version>.tar.gz`, with the version checked against
`Cargo.toml`. It includes `DESCRIPTION`, an `INDEX` generated from
`python3 -I tools/matlab/gen_mex.py --list`, both license files and `COPYING`,
the shared `.m` helper, generated package functions, and the supplied MEX file.
The package test redirects both package lists and installation prefixes into a
temporary directory in a separate Octave process and removes it on completion.

## Build with MATLAB

Build the same release C archive first. In MATLAB on a compatible Linux host
with a configured C compiler supporting `__int128`, run from the checkout root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_sequences_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_sequences_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

MATLAB is not run by the gate because no MATLAB license is available there.
Running MATLAB `checkcode` and validating this build are owner steps (D54).
The Octave package builder uses Octave packaging utilities; MATLAB users use
`addpath` with the built gateway and the two source directories.

## API

All numeric inputs and ordinary outputs are `double`; full real numeric and
logical inputs are converted to double before the call. Integers must be finite,
integral, and within the C argument's range. Scalar functions broadcast compatible
array shapes. Vector functions accept rows or columns and return columns;
prefix functions take a scalar term count. The wrapper allocates C buffers and
scratch storage. All values are dimensionless. Domains and overflow rules match
[the Rust function index](../README.md#function-index) and [the C API](c-api.md).
Unsigned generic results use u64; transforms and exact recurrences use i128.

| C export | MATLAB call (arguments) | Result / fields |
|---|---|---|
| `rm_sequences_bell` | `ricemath.sequences.bell(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_berlekamp_massey` | `ricemath.sequences.berlekamp_massey(seq, p)` | Double column of terms or coefficients |
| `rm_sequences_big_omega` | `ricemath.sequences.big_omega(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_binomial` | `ricemath.sequences.binomial(n, k)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_binomial_transform` | `ricemath.sequences.binomial_transform(a)` | Double column of terms or coefficients |
| `rm_sequences_catalan` | `ricemath.sequences.catalan(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_distinct_partitions_into` | `ricemath.sequences.distinct_partitions_into(out_len)` | Double column of terms or coefficients |
| `rm_sequences_divisor_count` | `ricemath.sequences.divisor_count(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_divisor_sigma` | `ricemath.sequences.divisor_sigma(k, n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_double_factorial` | `ricemath.sequences.double_factorial(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_euler_transform` | `ricemath.sequences.euler_transform(a)` | Double column of terms or coefficients |
| `rm_sequences_factorial` | `ricemath.sequences.factorial(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_fibonacci` | `ricemath.sequences.fibonacci(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_fibonacci_index` | `ricemath.sequences.fibonacci_index(x)` | Struct: `out` index, `found` (0 or 1) |
| `rm_sequences_fibonacci_into` | `ricemath.sequences.fibonacci_into(out_len)` | Double column of terms or coefficients |
| `rm_sequences_guess_linear_recurrence` | `ricemath.sequences.guess_linear_recurrence(seq)` | Struct: `out` coefficient column, `found` (0 or 1) |
| `rm_sequences_inverse_binomial_transform` | `ricemath.sequences.inverse_binomial_transform(a)` | Double column of terms or coefficients |
| `rm_sequences_inverse_euler_transform` | `ricemath.sequences.inverse_euler_transform(b)` | Double column of terms or coefficients |
| `rm_sequences_inverse_mobius_transform` | `ricemath.sequences.inverse_mobius_transform(a)` | Double column of terms or coefficients |
| `rm_sequences_is_prime` | `ricemath.sequences.is_prime(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_linear_recurrence_nth` | `ricemath.sequences.linear_recurrence_nth(coeffs, init, n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_linear_recurrence_nth_mod` | `ricemath.sequences.linear_recurrence_nth_mod(coeffs, init, n, p)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_lucas` | `ricemath.sequences.lucas(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_mobius` | `ricemath.sequences.mobius(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_mobius_transform` | `ricemath.sequences.mobius_transform(a)` | Double column of terms or coefficients |
| `rm_sequences_next_prime` | `ricemath.sequences.next_prime(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_nth_prime` | `ricemath.sequences.nth_prime(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_omega` | `ricemath.sequences.omega(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_partitions_into` | `ricemath.sequences.partitions_into(out_len)` | Double column of terms or coefficients |
| `rm_sequences_polygonal` | `ricemath.sequences.polygonal(s, n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_polygonal_index` | `ricemath.sequences.polygonal_index(s, x)` | Struct: `out` index, `found` (0 or 1) |
| `rm_sequences_prev_prime` | `ricemath.sequences.prev_prime(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_primes_into` | `ricemath.sequences.primes_into(out_len)` | Double column of terms or coefficients |
| `rm_sequences_pyramidal` | `ricemath.sequences.pyramidal(s, n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_stirling1` | `ricemath.sequences.stirling1(n, k)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_stirling2` | `ricemath.sequences.stirling2(n, k)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_subfactorial` | `ricemath.sequences.subfactorial(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_totient` | `ricemath.sequences.totient(n)` | Double array; `is_prime` is 0 or 1 |
| `rm_sequences_version` | `ricemath.sequences.version()` | Version character string |

C error helpers `rm_sequences_error_kind` and `rm_sequences_error_kind_name`
are used internally; they have no public MATLAB function. The version helper
is listed above. Membership absence succeeds with `found = 0` and `out = 0`;
guess absence succeeds with `found = 0` and an empty column in `out`.

Two output forms are available for each function:

```matlab
result = ricemath.sequences.totient(36);
[result, err] = ricemath.sequences.totient(0);
```

With one output (or none), a C error throws an exception. Its identifier is
`ricemath:sequences:<kind_name>`: `invalid_input`, `overflow`, `no_value`,
`null_pointer`, `panic`, or `unknown_error`; unrecognized kinds use `unknown`.
With two outputs, a C failure returns `result = []` and a detail struct `err`;
on success `err = []`. One failing element discards the whole broadcast result.
Argument conversion/shape failures and gateway loading failures still throw,
even with two outputs.

The error struct has `status` (full encoded C status), `code` (detail code),
`kind_name`, `set` (numeric-field validity mask), `field` (argument name),
`reason`, and `message`. `expected`, `found`, `index`, `expected_value`, and
`found_value` exist only when their corresponding mask bits are set. Integer
context fields are uint64. Kind is `mod(err.status, 256)`; C parameter position
is `floor(err.status / 256) - 1`, with -1 meaning unspecified. Pointer/length
pairs count separately in C positions. Invalid input messages include the
field and reason; other messages include kind and reason. No library error
state persists between calls.

## Bits

The core computes exact integers or reports checked overflow. The ordinary
MATLAB API converts them to double, so integers above `flintmax` (2^53) can
round. Passing uint64 through the ordinary form also converts it to double;
retain exact integer words when bit preservation matters. The example uses
`%.12g` for small values only.

The replay interface takes one struct with `slots`, a uint64 vector in the
numbered ABI format used by the native `fixture_results` example. It returns
raw uint64 result words, including low/high words for wide integers, without
converting integer results to double. Length slots use double bit patterns;
signed wide integers use two's complement. This form is intended for replay;
see [test_replay.m](../matlab/tests/test_replay.m) for encoding and decoding.
The gate compares every generated fixture record's exact result words, status,
and argument detail, without numeric tolerance.

## Lint and tests

From the checkout root:

```sh
python3 -I tools/matlab/gen_mex.py --check
mh_style matlab/
mh_lint matlab/
mh_metric --ci matlab/
nice -n 10 tools/gate.sh
```

The gate also applies GCC warnings and analysis, clang-tidy, and cppcheck to the
C gateway. Never hand-edit `matlab/generated/`; the generated check compares it
with the C header. The test step builds the gateway, produces native fixture
records, and runs every `matlab/tests/test_*.m` through `%!test` blocks:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-sequences-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_SEQUENCES_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` checks every function name, the script text, and each output line;
a changed output line reports its line number. `test_pkg.m` builds, installs,
loads, calls, and uninstalls the temporary package with checkout binding paths
removed. Its cleanup removes temporary folders even on failure. Tests run in
under one minute. Allowed lint exception syntax is
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`; exceptions require a specific reason.

## Example

[example.m](../matlab/examples/example.m) makes five calls from different
modules and uses the two-output error form. `test_docs.m` runs it with `evalc`
and compares its output with the block after the marker below.

```matlab
% Example of the MATLAB/Octave sequence functions and returned error detail.
% Copyright (c) 2026 Kevin J. Rice
fprintf('fibonacci(10) = %.12g\n', ricemath.sequences.fibonacci(10));
fprintf('binomial(10, 3) = %.12g\n', ricemath.sequences.binomial(10, 3));
fprintf('factorial(6) = %.12g\n', ricemath.sequences.factorial(6));
fprintf('totient(36) = %.12g\n', ricemath.sequences.totient(36));
fprintf('next_prime(100) = %.12g\n', ricemath.sequences.next_prime(100));
[result, err] = ricemath.sequences.totient(0);
fprintf('totient(0): code=%.12g kind=%s field=%s reason=%s\n', ...
        err.code, err.kind_name, err.field, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
fibonacci(10) = 55
binomial(10, 3) = 120
factorial(6) = 720
totient(36) = 12
next_prime(100) = 101
totient(0): code=257 kind=invalid_input field=n reason=must be positive
```
