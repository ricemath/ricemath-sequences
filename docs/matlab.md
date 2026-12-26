# ricemath-sequences, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md)

## In plain words

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type that you chose, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

Students, teachers, programmers and puzzle fans use it. Anyone who needs exact counting numbers can use it.

Example: `binomial(12, 5)` gives 792. This is the number of ways to pick 5 players from 12.

Use the package name `ricemath.sequences`. MATLAB and Octave have 38 functions in it, and a `version` helper.

## Install

No registry holds this package yet. Build it from a checkout of the repository. These versions work today:

- **Octave:** version 8 or later, on Linux. The build makes a local Octave package.
- **MATLAB:** release R2018a or later, on a Linux host with a C compiler.
- Both need Rust and Cargo, to build the C library, and a C99 compiler.

What differs between MATLAB and Octave:

- Octave can install the package with `pkg install`. MATLAB uses `addpath` with the built gateway.
- The gate runs the tests in Octave. It does not run MATLAB, because it has no MATLAB licence.
- The calls, the results and the error identifiers are the same in both.

The import line is `addpath('matlab/src', 'matlab/generated', 'target/matlab');` from the checkout root.

### Build with Octave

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

### Build with MATLAB

Build the same release C archive first. In MATLAB on a compatible Linux host
with a configured C compiler supporting `__int128`, run from the checkout root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_sequences_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_sequences_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```


## Quick start

This program gets results from five functions and shows an error with the two-output form:

[example.m](https://github.com/ricemath/ricemath-sequences/blob/main/matlab/examples/example.m) makes five calls from different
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

This program catches an error with `try` and `catch`:

```matlab
try
    ricemath.sequences.totient(0);
catch err
    disp(err.identifier);
end
```

Printed result:

```text
ricemath:sequences:invalid_input
```

## Functions

Words used below:

- A **sequence** is a list of numbers in a fixed order. A **term** is one number in that list.
- An **index** is the place of a term. It starts at 0 unless the function says otherwise.
- A **recurrence** is a rule that gets a term from earlier terms. Its **coefficients** multiply those terms.
- A **modulus** is the number used for division to get a remainder. A **residue** is that remainder.
- A **transform** turns one sequence into another.
- An **overflow** means that a result or a checked calculation is too large for the integer type.
- **Dimensionless** means that the value has no physical unit, such as metres or seconds.

Every function has the package name `ricemath.sequences`. Click a name to read its section.

| Function | What it gives |
|---|---|
| [`ricemath.sequences.version`](#version) | Version character row |
| [`ricemath.sequences.abc_quality`](#abc_quality) | Double array |
| [`ricemath.sequences.bell`](#bell) | Double array |
| [`ricemath.sequences.berlekamp_massey`](#berlekamp_massey) | Double column |
| [`ricemath.sequences.big_omega`](#big_omega) | Double array |
| [`ricemath.sequences.binomial`](#binomial) | Double array |
| [`ricemath.sequences.binomial_transform`](#binomial_transform) | Double column |
| [`ricemath.sequences.catalan`](#catalan) | Double array |
| [`ricemath.sequences.distinct_partitions_into`](#distinct_partitions_into) | Double column |
| [`ricemath.sequences.divisor_count`](#divisor_count) | Double array |
| [`ricemath.sequences.divisor_sigma`](#divisor_sigma) | Double array |
| [`ricemath.sequences.double_factorial`](#double_factorial) | Double array |
| [`ricemath.sequences.euler_transform`](#euler_transform) | Double column |
| [`ricemath.sequences.factorial`](#factorial) | Double array |
| [`ricemath.sequences.fibonacci`](#fibonacci) | Double array |
| [`ricemath.sequences.fibonacci_index`](#fibonacci_index) | Struct with `out` and `found` |
| [`ricemath.sequences.fibonacci_into`](#fibonacci_into) | Double column |
| [`ricemath.sequences.guess_linear_recurrence`](#guess_linear_recurrence) | Struct with `out` and `found` |
| [`ricemath.sequences.inverse_binomial_transform`](#inverse_binomial_transform) | Double column |
| [`ricemath.sequences.inverse_euler_transform`](#inverse_euler_transform) | Double column |
| [`ricemath.sequences.inverse_mobius_transform`](#inverse_mobius_transform) | Double column |
| [`ricemath.sequences.is_prime`](#is_prime) | Double array |
| [`ricemath.sequences.is_prime_u128`](#is_prime_u128) | Double array |
| [`ricemath.sequences.linear_recurrence_nth`](#linear_recurrence_nth) | Double array |
| [`ricemath.sequences.linear_recurrence_nth_mod`](#linear_recurrence_nth_mod) | Double array |
| [`ricemath.sequences.lucas`](#lucas) | Double array |
| [`ricemath.sequences.mobius`](#mobius) | Double array |
| [`ricemath.sequences.mobius_transform`](#mobius_transform) | Double column |
| [`ricemath.sequences.next_prime`](#next_prime) | Double array |
| [`ricemath.sequences.nth_prime`](#nth_prime) | Double array |
| [`ricemath.sequences.omega`](#omega) | Double array |
| [`ricemath.sequences.partitions_into`](#partitions_into) | Double column |
| [`ricemath.sequences.polygonal`](#polygonal) | Double array |
| [`ricemath.sequences.polygonal_index`](#polygonal_index) | Struct with `out` and `found` |
| [`ricemath.sequences.prev_prime`](#prev_prime) | Double array |
| [`ricemath.sequences.primes_into`](#primes_into) | Double column |
| [`ricemath.sequences.pyramidal`](#pyramidal) | Double array |
| [`ricemath.sequences.radical`](#radical) | Double array |
| [`ricemath.sequences.stirling1`](#stirling1) | Double array |
| [`ricemath.sequences.stirling2`](#stirling2) | Double array |
| [`ricemath.sequences.subfactorial`](#subfactorial) | Double array |
| [`ricemath.sequences.totient`](#totient) | Double array |

### `bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

- **Call:** `ricemath.sequences.bell(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the number of items to group | Integer index or count, 0 through 4294967295. |

- **Result:** A double scalar or array. The Bell number B(n). The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.bell(6);
disp(mat2str(result));
```

Printed result:

```text
203
```

- **Method:** It builds a triangle of sums, in vector order, and reads the last entry.

### `berlekamp_massey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

- **Call:** `ricemath.sequences.berlekamp_massey(seq, p)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | real numeric or logical vector (row or column) | none (dimensionless) | the terms of the list | Integer residue range, each value from 0 through p - 1. |
| `p` | real numeric or logical scalar | none (dimensionless) | the modulus | Integer prime, 2 through 2^64 - 2048. |

- **Result:** A double column vector. The coefficients of the shortest recurrence, in order. The number of coefficients is its order L. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use a prime p. Each residue must be less than p.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.berlekamp_massey([1 1 2 3 5 8 13 21], 1009);
disp(mat2str(result));
```

Printed result:

```text
[1;1]
```

- **Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

### `big_omega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

- **Call:** `ricemath.sequences.big_omega(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the index or the number to test | Integer count, 1 through 2^64 - 2048. |

- **Result:** A double scalar or array. The number of prime factors with repeats. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n greater than zero.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.big_omega(360);
disp(mat2str(result));
```

Printed result:

```text
6
```

- **Method:** It splits n into prime factors and adds the powers.

### `binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

- **Call:** `ricemath.sequences.binomial(n, k)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the size of the set | Integer index or count, 0 through 2^64 - 2048. |
| `k` | real numeric or logical scalar or array | none (dimensionless) | the number to choose | Integer index or count, 0 through 2^64 - 2048. |

- **Result:** A double scalar or array. The binomial coefficient C(n, k). The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.binomial(12, 5);
disp(mat2str(result));
```

Printed result:

```text
792
```

- **Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

### `binomial_transform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

- **Call:** `ricemath.sequences.binomial_transform(a)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real numeric or logical vector (row or column) | none (dimensionless) | the terms of the input list | Integer terms from -2^127 through 2^127 - 2^74, in vector order, at most 128 terms. |

- **Result:** A double column vector. The transformed terms, starting at index 0. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use at most 128 terms.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.binomial_transform([1 1 1 1 1]);
disp(mat2str(result));
```

Printed result:

```text
[1;2;4;8;16]
```

- **Method:** It sums each term with its binomial weight, with checked arithmetic.

### `catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

- **Call:** `ricemath.sequences.catalan(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the zero-based Catalan index | Integer index or count, 0 through 4294967295. |

- **Result:** A double scalar or array. The Catalan number C(n). The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.catalan(10);
disp(mat2str(result));
```

Printed result:

```text
16796
```

- **Method:** It builds each term from the term before it with an exact division.

### `distinct_partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

- **Call:** `ricemath.sequences.distinct_partitions_into(out_len)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out_len` | real numeric or logical scalar | none (dimensionless) | the number of terms to give | Integer term count, 0 through 2^64 - 2048, subject to available array memory; the unsigned 64-bit result holds at most 792 terms. |

- **Result:** A double column vector. The counts q(0), q(1), and so on. Each count uses distinct positive parts. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.distinct_partitions_into(8);
disp(mat2str(result));
```

Printed result:

```text
[1;1;1;2;2;3;4;5]
```

- **Method:** It adds each part size in turn, in reverse order, with exact sums.

### `divisor_count`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

- **Call:** `ricemath.sequences.divisor_count(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the index or the number to test | Integer count, 1 through 2^64 - 2048. |

- **Result:** A double scalar or array. The number of divisors of n. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n greater than zero.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.divisor_count(36);
disp(mat2str(result));
```

Printed result:

```text
9
```

- **Method:** It splits n into prime factors and multiplies the powers plus 1.

### `divisor_sigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

- **Call:** `ricemath.sequences.divisor_sigma(k, n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | real numeric or logical scalar or array | none (dimensionless) | the exponent of each divisor | Dimensionless integer exponent, 0 through 4294967295. |
| `n` | real numeric or logical scalar or array | none (dimensionless) | the positive number whose divisors to sum | Integer count, 1 through 2^64 - 2048. |

- **Result:** A double scalar or array. The sum of d to the power k, over all divisors d of n. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n greater than zero.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.divisor_sigma(1, 12);
disp(mat2str(result));
```

Printed result:

```text
28
```

- **Method:** It splits n into prime factors and multiplies the sum for each prime.

### `double_factorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

- **Call:** `ricemath.sequences.double_factorial(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the first factor, followed by n - 2, n - 4, and so on | Integer index or count, 0 through 4294967295. |

- **Result:** A double scalar or array. n!! The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.double_factorial(9);
disp(mat2str(result));
```

Printed result:

```text
945
```

- **Method:** It multiplies every second number with checked arithmetic.

### `euler_transform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

- **Call:** `ricemath.sequences.euler_transform(a)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real numeric or logical vector (row or column) | none (dimensionless) | the terms of the input list | Integer terms from -2^127 through 2^127 - 2^74, in vector order, indexed from one. |

- **Result:** A double column vector. The transformed terms, starting at index 1. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.euler_transform([1 1 1 1 1]);
disp(mat2str(result));
```

Printed result:

```text
[1;2;3;5;7]
```

- **Method:** It builds the output with a sum over divisors and an exact division.

### `factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

- **Call:** `ricemath.sequences.factorial(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the number of items to arrange | Integer index or count, 0 through 4294967295. |

- **Result:** A double scalar or array. n! The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.factorial(10);
disp(mat2str(result));
```

Printed result:

```text
3628800
```

- **Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

### `fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

- **Call:** `ricemath.sequences.fibonacci(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the zero-based Fibonacci index | Integer index or count, 0 through 4294967295. |

- **Result:** A double scalar or array. The Fibonacci number F(n). The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.fibonacci(10);
disp(mat2str(result));
```

Printed result:

```text
55
```

- **Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `fibonacci_index`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

- **Call:** `ricemath.sequences.fibonacci_index(x)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric or logical scalar or array | none (dimensionless) | the value to look up | Integer value, 0 through 2^128 - 2^75. |

- **Result:** A struct. `out` is a double index n when x is a Fibonacci number. `found` is a double flag: 1 when the index exists, or 0 otherwise. When `found` is 0, `out` is 0. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
r = ricemath.sequences.fibonacci_index(55);
disp(mat2str([r.out r.found]));
```

Printed result:

```text
[10 1]
```

- **Method:** It walks up the Fibonacci numbers until it reaches or passes x.

### `fibonacci_into`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

- **Call:** `ricemath.sequences.fibonacci_into(out_len)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out_len` | real numeric or logical scalar | none (dimensionless) | the number of terms to give | Integer term count, 0 through 2^64 - 2048, subject to available array memory; the unsigned 64-bit result holds at most 94 terms. |

- **Result:** A double column vector. The terms F(0), F(1), and so on. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.fibonacci_into(8);
disp(mat2str(result));
```

Printed result:

```text
[0;1;1;2;3;5;8;13]
```

- **Method:** It adds the two previous terms along the buffer.

### `guess_linear_recurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

- **Call:** `ricemath.sequences.guess_linear_recurrence(seq)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | real numeric or logical vector (row or column) | none (dimensionless) | the terms of the list | Integer terms from -2^127 through 2^127 - 2^74, in vector order. |

- **Result:** A struct. `out` is a double column of recurrence coefficients. `found` is a double flag: 1 when a rule was found, or 0 otherwise. When `found` is 0, `out` is an empty column. A found rule of order L uses at least 2 L input terms. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
r = ricemath.sequences.guess_linear_recurrence([1 1 2 3 5 8 13 21]);
disp(mat2str(r.out));
disp(mat2str(r.found));
```

Printed result:

```text
[1;1]
1
```

- **Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

### `inverse_binomial_transform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

- **Call:** `ricemath.sequences.inverse_binomial_transform(a)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real numeric or logical vector (row or column) | none (dimensionless) | the terms of the input list | Integer terms from -2^127 through 2^127 - 2^74, in vector order, at most 128 terms. |

- **Result:** A double column vector. The recovered terms, starting at index 0. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use at most 128 terms.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.inverse_binomial_transform([1 3 9 27 81]);
disp(mat2str(result));
```

Printed result:

```text
[1;2;4;8;16]
```

- **Method:** It sums each term with its binomial weight and an alternating sign.

### `inverse_euler_transform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

- **Call:** `ricemath.sequences.inverse_euler_transform(b)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | real numeric or logical vector (row or column) | none (dimensionless) | the terms of the input list | Integer terms from -2^127 through 2^127 - 2^74, in vector order, indexed from one. |

- **Result:** A double column vector. The recovered terms, starting at index 1. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.inverse_euler_transform([1 2 4 8 14]);
disp(mat2str(result));
```

Printed result:

```text
[1;1;2;3;4]
```

- **Method:** It solves for each term in turn with exact arithmetic.

### `inverse_mobius_transform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

- **Call:** `ricemath.sequences.inverse_mobius_transform(a)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real numeric or logical vector (row or column) | none (dimensionless) | the terms of the input list | Integer terms from -2^127 through 2^127 - 2^74, in vector order, indexed from one. |

- **Result:** A double column vector. The divisor sums, starting at index 1. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.inverse_mobius_transform([1 3 4 7 6 12]);
disp(mat2str(result));
```

Printed result:

```text
[1;4;5;11;7;20]
```

- **Method:** It adds the terms at every divisor of each place.

### `is_prime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

- **Call:** `ricemath.sequences.is_prime(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the number to test | Integer value, 0 through 2^64 - 2048. |

- **Result:** A double scalar or array. 1 for a prime number, or 0 otherwise. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.is_prime(97);
disp(mat2str(result));
```

Printed result:

```text
1
```

- **Method:** It uses a fixed test that is correct for every `u64`.

### `linear_recurrence_nth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

- **Call:** `ricemath.sequences.linear_recurrence_nth(coeffs, init, n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | real numeric or logical vector (row or column) | none (dimensionless) | the coefficients of the rule | Nonempty integer coefficients from -2^127 through 2^127 - 2^74, in vector order, length L. |
| `init` | real numeric or logical vector (row or column) | none (dimensionless) | the first terms | Integer initial term range in i128, in vector order, exactly L terms. |
| `n` | real numeric or logical scalar | none (dimensionless) | the index or the number to test | Integer index, 0 through 2^64 - 2048. |

- **Result:** A double scalar. The term at index n of the recurrence. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use nonempty coefficients and the same number of initial terms.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.linear_recurrence_nth([1 1], [0 1], 10);
disp(mat2str(result));
```

Printed result:

```text
55
```

- **Method:** It runs the rule n times with checked arithmetic.

### `linear_recurrence_nth_mod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

- **Call:** `ricemath.sequences.linear_recurrence_nth_mod(coeffs, init, n, p)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | real numeric or logical vector (row or column) | none (dimensionless) | the coefficients of the rule | Nonempty integer residue range, in vector order, 0 through p - 1, length L. |
| `init` | real numeric or logical vector (row or column) | none (dimensionless) | the first terms | Integer residue range, in vector order, 0 through p - 1, exactly L terms. |
| `n` | real numeric or logical scalar | none (dimensionless) | the index or the number to test | Integer index, 0 through 2^64 - 2048. |
| `p` | real numeric or logical scalar | none (dimensionless) | the modulus | Integer modulus, 2 through 2^64 - 2048. |

- **Result:** A double scalar. The remainder of the term at index n after division by p. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use p at least 2, nonempty coefficients, and equally many initial terms. Each residue must be less than p.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.linear_recurrence_nth_mod([1 1], [0 1], 10, 7);
disp(mat2str(result));
```

Printed result:

```text
6
```

- **Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

### `lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

- **Call:** `ricemath.sequences.lucas(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the zero-based Lucas index | Integer index, 0 through 4294967295. |

- **Result:** A double scalar or array. The Lucas number L(n). The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.lucas(10);
disp(mat2str(result));
```

Printed result:

```text
123
```

- **Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

- **Call:** `ricemath.sequences.mobius(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the index or the number to test | Integer count, 1 through 2^64 - 2048. |

- **Result:** A double scalar or array. The Moebius value: -1, 0 or 1. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n greater than zero.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.mobius(30);
disp(mat2str(result));
```

Printed result:

```text
-1
```

- **Method:** It splits n into prime factors and looks at their powers.

### `mobius_transform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

- **Call:** `ricemath.sequences.mobius_transform(a)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real numeric or logical vector (row or column) | none (dimensionless) | the terms of the input list | Integer terms from -2^127 through 2^127 - 2^74, in vector order, indexed from one. |

- **Result:** A double column vector. The transformed terms, starting at index 1. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.mobius_transform([1 2 3 4 5 6]);
disp(mat2str(result));
```

Printed result:

```text
[1;1;2;2;4;2]
```

- **Method:** It sums each term with the Moebius value of the quotient.

### `motzkin`

**In plain words:** Tells you the n-th Motzkin number. It counts the ways to draw non-crossing chords between n points on a circle. The C export is `rm_sequences_motzkin`.

- **Call:** `ricemath.sequences.motzkin(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the zero-based index | Integer index, 0 through 4294967295. |

- **Result:** A double scalar or array. The number for index n. The unit is none (dimensionless). A value above 2^53 rounds to the nearest double.
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: the result does not fit the unsigned 64-bit type. Use a smaller index.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.motzkin(10);
disp(mat2str(result));
```

Printed result:

```text
2188
```

- **Method:** It runs an exact recurrence in 64-bit integers.

### `motzkin_u128`

**In plain words:** Tells you the n-th Motzkin number. It counts the ways to draw non-crossing chords between n points on a circle. The result type is 128-bit. The C export is `rm_sequences_motzkin_u128`.

- **Call:** `ricemath.sequences.motzkin_u128(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the zero-based index | Integer index, 0 through 4294967295. |

- **Result:** A double scalar or array. The number for index n. The unit is none (dimensionless). A value above 2^53 rounds to the nearest double.
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: the result does not fit the unsigned 128-bit type. Use a smaller index.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.motzkin_u128(10);
disp(mat2str(result));
```

Printed result:

```text
2188
```

- **Method:** It runs an exact recurrence in 128-bit integers.

### `next_prime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

- **Call:** `ricemath.sequences.next_prime(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the value below the required prime | Integer value, 0 through 2^64 - 2048. |

- **Result:** A double scalar or array. The smallest prime above n. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.next_prime(100);
disp(mat2str(result));
```

Printed result:

```text
101
```

- **Method:** It tests n+1, n+2 and so on until it finds a prime.

### `nth_prime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

- **Call:** `ricemath.sequences.nth_prime(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the prime index, starting at 1 | Integer index, 1 through 4294967295. |

- **Result:** A double scalar or array. The n-th prime. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n at least 1.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.nth_prime(10);
disp(mat2str(result));
```

Printed result:

```text
29
```

- **Method:** It walks the primes in order and counts them.

### `omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

- **Call:** `ricemath.sequences.omega(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the index or the number to test | Integer count, 1 through 2^64 - 2048. |

- **Result:** A double scalar or array. The number of different prime factors. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n greater than zero.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.omega(360);
disp(mat2str(result));
```

Printed result:

```text
3
```

- **Method:** It splits n into prime factors and counts them once each.

### `partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

- **Call:** `ricemath.sequences.partitions_into(out_len)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out_len` | real numeric or logical scalar | none (dimensionless) | the number of terms to give | Integer term count, 0 through 2^64 - 2048, subject to available array memory; the unsigned 64-bit result holds at most 417 terms. |

- **Result:** A double column vector. The counts p(0), p(1), and so on. Each count uses positive parts, with repeats allowed. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.partitions_into(8);
disp(mat2str(result));
```

Printed result:

```text
[1;1;2;3;5;7;11;15]
```

- **Method:** It adds each part size in turn, with exact sums.

### `polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

- **Call:** `ricemath.sequences.polygonal(s, n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | real numeric or logical scalar or array | none (dimensionless) | the number of sides | Integer side count, 3 through 4294967295. |
| `n` | real numeric or logical scalar or array | none (dimensionless) | the zero-based polygonal index | Integer index or count, 0 through 2^64 - 2048. |

- **Result:** A double scalar or array. The n-th s-gonal number. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use s at least 3.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.polygonal(5, 4);
disp(mat2str(result));
```

Printed result:

```text
22
```

- **Method:** It uses the closed formula for the sum of an arithmetic series.

### `polygonal_index`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

- **Call:** `ricemath.sequences.polygonal_index(s, x)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | real numeric or logical scalar or array | none (dimensionless) | the number of sides | Integer side count, 3 through 4294967295. |
| `x` | real numeric or logical scalar or array | none (dimensionless) | the value to look up | Integer value, 0 through 2^64 - 2048. |

- **Result:** A struct. `out` is a double index n when x is a s-gonal number. `found` is a double flag: 1 when the index exists, or 0 otherwise. When `found` is 0, `out` is 0. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use s at least 3.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
r = ricemath.sequences.polygonal_index(3, 10);
disp(mat2str([r.out r.found]));
```

Printed result:

```text
[4 1]
```

- **Method:** It solves the polygon formula for n and checks the answer.

### `prev_prime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

- **Call:** `ricemath.sequences.prev_prime(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the value above the required prime | Integer value, 0 through 2^64 - 2048. |

- **Result:** A double scalar or array. The largest prime below n. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:no_value`: no prime exists below n. Use n greater than 2.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.prev_prime(100);
disp(mat2str(result));
```

Printed result:

```text
97
```

- **Method:** It tests n-1, n-2 and so on down until it finds a prime.

### `prime_count_work_len`

**In plain words:** Tells you how many 64-bit work entries the prime count needs for x. The plain prime count is not offered here: it needs a caller work buffer. The C export is `rm_sequences_prime_count_work_len`.

- **Call:** `ricemath.sequences.prime_count_work_len(x)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric or logical scalar or array | none (dimensionless) | the upper bound of the prime count | Integer, 0 through 18446744073709551615. |

- **Result:** A double scalar or array. The number of work entries: 2 (floor(sqrt(x)) + 1). The unit is entries.
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.prime_count_work_len(100);
disp(mat2str(result));
```

Printed result:

```text
22
```

- **Method:** It computes the integer square root of x and doubles it plus 2.

### `primes_into`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

- **Call:** `ricemath.sequences.primes_into(out_len)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Inputs are vectors or scalars as listed below.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out_len` | real numeric or logical scalar | none (dimensionless) | the number of terms to give | Integer prime count, 0 through 2^64 - 2048, subject to available array memory. |

- **Result:** A double column vector. The first out_len primes, starting at 2. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.primes_into(8);
disp(mat2str(result));
```

Printed result:

```text
[2;3;5;7;11;13;17;19]
```

- **Method:** It walks the primes in order with a prime test.

### `pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

- **Call:** `ricemath.sequences.pyramidal(s, n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | real numeric or logical scalar or array | none (dimensionless) | the number of sides | Integer side count, 3 through 4294967295. |
| `n` | real numeric or logical scalar or array | none (dimensionless) | the number of polygonal layers | Integer index or count, 0 through 2^64 - 2048. |

- **Result:** A double scalar or array. The s-gonal pyramidal number. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use s at least 3.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.pyramidal(3, 4);
disp(mat2str(result));
```

Printed result:

```text
20
```

- **Method:** It sums the polygon layers with an exact formula.

### `schroeder_large`

**In plain words:** Tells you the n-th large Schroeder number. It counts lattice paths with steps right, up and diagonal that stay on one side of the diagonal. The C export is `rm_sequences_schroeder_large`.

- **Call:** `ricemath.sequences.schroeder_large(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the zero-based index | Integer index, 0 through 4294967295. |

- **Result:** A double scalar or array. The number for index n. The unit is none (dimensionless). A value above 2^53 rounds to the nearest double.
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: the result does not fit the unsigned 64-bit type. Use a smaller index.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.schroeder_large(5);
disp(mat2str(result));
```

Printed result:

```text
394
```

- **Method:** It runs an exact recurrence in 64-bit integers.

### `schroeder_large_u128`

**In plain words:** Tells you the n-th large Schroeder number. It counts lattice paths with steps right, up and diagonal that stay on one side of the diagonal. The result type is 128-bit. The C export is `rm_sequences_schroeder_large_u128`.

- **Call:** `ricemath.sequences.schroeder_large_u128(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the zero-based index | Integer index, 0 through 4294967295. |

- **Result:** A double scalar or array. The number for index n. The unit is none (dimensionless). A value above 2^53 rounds to the nearest double.
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: the result does not fit the unsigned 128-bit type. Use a smaller index.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.schroeder_large_u128(5);
disp(mat2str(result));
```

Printed result:

```text
394
```

- **Method:** It runs an exact recurrence in 128-bit integers.

### `schroeder_small`

**In plain words:** Tells you the n-th small Schroeder number. It is half of the large Schroeder number, for n at least 1. The C export is `rm_sequences_schroeder_small`.

- **Call:** `ricemath.sequences.schroeder_small(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the zero-based index | Integer index, 0 through 4294967295. |

- **Result:** A double scalar or array. The number for index n. The unit is none (dimensionless). A value above 2^53 rounds to the nearest double.
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: the result does not fit the unsigned 64-bit type. Use a smaller index.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.schroeder_small(5);
disp(mat2str(result));
```

Printed result:

```text
197
```

- **Method:** It runs an exact recurrence in 64-bit integers.

### `schroeder_small_u128`

**In plain words:** Tells you the n-th small Schroeder number. It is half of the large Schroeder number, for n at least 1. The result type is 128-bit. The C export is `rm_sequences_schroeder_small_u128`.

- **Call:** `ricemath.sequences.schroeder_small_u128(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the zero-based index | Integer index, 0 through 4294967295. |

- **Result:** A double scalar or array. The number for index n. The unit is none (dimensionless). A value above 2^53 rounds to the nearest double.
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: the result does not fit the unsigned 128-bit type. Use a smaller index.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.schroeder_small_u128(5);
disp(mat2str(result));
```

Printed result:

```text
197
```

- **Method:** It runs an exact recurrence in 128-bit integers.

### `stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

- **Call:** `ricemath.sequences.stirling1(n, k)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the number of items | Integer element count, 0 through 65535. |
| `k` | real numeric or logical scalar or array | none (dimensionless) | the number of cycles | Integer index or count, 0 through 4294967295. |

- **Result:** A double scalar or array. The unsigned Stirling number of the first kind c(n, k). The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n at most 65535.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.stirling1(5, 2);
disp(mat2str(result));
```

Printed result:

```text
50
```

- **Method:** It updates a narrow band of values with an exact sum for each cycle.

### `stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

- **Call:** `ricemath.sequences.stirling2(n, k)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the number of items | Integer element count, 0 through 65535. |
| `k` | real numeric or logical scalar or array | none (dimensionless) | the number of nonempty groups | Integer index or count, 0 through 4294967295. |

- **Result:** A double scalar or array. The Stirling number of the second kind S(n, k). The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n at most 65535.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.stirling2(5, 2);
disp(mat2str(result));
```

Printed result:

```text
15
```

- **Method:** It updates a narrow band of values with an exact sum for each group.

### `subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

- **Call:** `ricemath.sequences.subfactorial(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the number of items to arrange with none in its starting place | Integer index or count, 0 through 4294967295. |

- **Result:** A double scalar or array. The subfactorial !n. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `ricemath:sequences:overflow`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.subfactorial(5);
disp(mat2str(result));
```

Printed result:

```text
44
```

- **Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

### `totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

- **Call:** `ricemath.sequences.totient(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the index or the number to test | Integer count, 1 through 2^64 - 2048. |

- **Result:** A double scalar or array. Euler's totient of n. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n greater than zero.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.totient(36);
disp(mat2str(result));
```

Printed result:

```text
12
```

- **Method:** It splits n into prime factors and applies the product formula.

### `zigzag`

**In plain words:** Gives the n-th zigzag (Euler) number. The C export is `rm_sequences_zigzag`. The work memory is made by the function, so you do not size it.

- **Call:** `ricemath.sequences.zigzag(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the zero-based index | Integer index, 0 through 4294967295. |

- **Result:** A double scalar or array. Values beyond flintmax are rounded to the nearest double; use `zigzag_u128` for the 128-bit form.
- **Errors:**
  - `ricemath:sequences:overflow`: the value does not fit the C result type.
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value.
- **Example:**

```matlab
result = ricemath.sequences.zigzag(10);
```

- **Method:** The C library computes the value with exact integer arithmetic and returns overflow instead of a wrapped value.

### `zigzag_u128`

**In plain words:** Gives the n-th zigzag (Euler) number as a 128-bit value. The C export is `rm_sequences_zigzag_u128`. The work memory is made by the function.

- **Call:** `ricemath.sequences.zigzag_u128(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double.
- **Inputs:** The same table as `zigzag`.
- **Result:** A double scalar or array. Values beyond flintmax are rounded to the nearest double.
- **Errors:** The same as `zigzag`.
- **Example:**

```matlab
result = ricemath.sequences.zigzag_u128(10);
```

- **Method:** The C library computes the value with exact 128-bit integer arithmetic and returns overflow instead of a wrapped value.

### `bernoulli`

**In plain words:** Gives the n-th Bernoulli number as a reduced fraction. The C export is `rm_sequences_bernoulli`. B_1 = -1/2.

- **Call:** `ricemath.sequences.bernoulli(n)` in MATLAB and Octave. Two outputs, `[result, err]`, are also accepted.
- **Inputs:** The same table as `zigzag`.
- **Result:** A double column `[numerator; denominator]`, reduced, with a positive denominator. Integers beyond flintmax are rounded to the nearest double.
- **Errors:** The same as `zigzag`.
- **Example:**

```matlab
result = ricemath.sequences.bernoulli(16);
```

The result is `[-3617; 510]`.

- **Method:** The C library computes the fraction with exact integer arithmetic and returns overflow when it does not fit.

### `genocchi`

**In plain words:** Gives the n-th Genocchi number, 2 (1 - 2^n) B_n. It is always a whole number. The C export is `rm_sequences_genocchi`.

- **Call:** `ricemath.sequences.genocchi(n)` in MATLAB and Octave.
- **Inputs:** The same table as `zigzag`.
- **Result:** A double scalar or array. Values beyond flintmax are rounded to the nearest double.
- **Errors:** The same as `zigzag`.
- **Example:**

```matlab
result = ricemath.sequences.genocchi(8);
```

The result is `17`.

- **Method:** The C library computes the value from the Bernoulli numbers with exact integer arithmetic and returns overflow when it does not fit.

### `zigzag_work_len`

**In plain words:** Tells you how many 128-bit work entries the zigzag number needs for n. The C export is `rm_sequences_zigzag_work_len`. It is used by the C library, and the MATLAB functions above make their work memory from n.

- **Call:** `ricemath.sequences.zigzag_work_len(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the zero-based index | Integer index, 0 through 4294967295. |

- **Result:** A double scalar or array. The number of work entries: 2 (n + 1). The unit is entries.
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.zigzag_work_len(10);
disp(mat2str(result));
```

Printed result:

```text
22
```

- **Method:** It doubles n + 1.

### `is_prime_u128`

**In plain words:** Tests whether a whole number up to 2^128 - 1 is prime. The result is 0 for composite, 1 for prime and 2 for probable prime. Below 2^64 the answer is exact. Above it, 2 means the Baillie-PSW test passed; no proof exists. The C export is `rm_sequences_is_prime_u128`.

- **Call:** `ricemath.sequences.is_prime_u128(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the number to test | Integer, 0 through 2^128 - 1. A double holds exact integers only through 2^53; use the exact slot form for larger values. |

- **Result:** A double scalar or array: 0, 1 or 2. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.is_prime_u128(97);
disp(mat2str(result));
```

Printed result:

```text
1
```

- **Method:** Trial division by small primes, then the Baillie-PSW test.

### `radical`

**In plain words:** Gives the radical of n: the product of its distinct prime factors. The C export is `rm_sequences_radical`.

- **Call:** `ricemath.sequences.radical(n)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real numeric or logical scalar or array | none (dimensionless) | the number to reduce | Integer, 1 through 2^64 - 1. |

- **Result:** A double scalar or array. The radical of n. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table; n = 0 is invalid.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.radical(360);
disp(mat2str(result));
```

Printed result:

```text
30
```

- **Method:** It factors n and multiplies the distinct primes.

### `abc_quality`

**In plain words:** Gives the quality of an abc triple: ln(c) divided by ln of the radical of a times b times c. The C export is `rm_sequences_abc_quality`.

- **Call:** `ricemath.sequences.abc_quality(a, b, c)` in MATLAB and Octave. A `single` input converts to double; numeric results are double. Scalar inputs expand to match compatible array sizes.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real numeric or logical scalar or array | none (dimensionless) | first term | Integer, 1 through 2^64 - 1. |
| `b` | real numeric or logical scalar or array | none (dimensionless) | second term | Integer, 1 through 2^64 - 1. |
| `c` | real numeric or logical scalar or array | none (dimensionless) | the sum a + b | Integer, 1 through 2^64 - 1. |

- **Result:** A double scalar or array. The quality. The unit is none (dimensionless).
- **Errors:**
  - `ricemath:sequences:invalid_input`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - Catch an error with `try ... catch err` and read `err.identifier`. With two outputs, `[result, err] = ...` returns C errors in `err`. Conversion and shape errors still throw.
- **Example:**

```matlab
result = ricemath.sequences.abc_quality(2, 6436341, 6436343);
fprintf('%.6f\n', result);
```

Printed result:

```text
1.629912
```

- **Method:** It factors a, b and c, forms the radical, and divides the two logarithms.

### `version`

**In plain words:** Tells you the version of the loaded library.

- **Call:** `ricemath.sequences.version()`.
- **Inputs:** None. Do not supply arguments.
- **Result:** A character row with the version text. It has no unit.
- **Errors:** The gateway must be on the path. If MATLAB cannot find it, repeat the Install steps.
- **Example:**

```matlab
disp(ricemath.sequences.version());
```

Printed result:

```text
0.1.2
```

- **Method:** It reads the version text from the loaded C library.

## Errors

A membership test with no index returns `found = 0` and `out = 0`.
A recurrence guess with no rule returns `found = 0` and an empty column in `out`.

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
Argument conversion, array size and gateway loading failures still throw,
even with two outputs. An incompatible array size can give a MATLAB or Octave
error identifier from the host, before the library is called.

The error struct has `status` (full encoded C status), `code` (detail code),
`kind_name`, `set` (numeric-field validity mask), `field` (argument name),
`reason`, and `message`. `expected`, `found`, `index`, `expected_value`, and
`found_value` exist only when their corresponding mask bits are set. Integer
context fields are uint64. Kind is `mod(err.status, 256)`; C parameter position
is `floor(err.status / 256) - 1`, with -1 meaning unspecified. Pointer/length
pairs count separately in C positions. Invalid input messages include the
field and reason; other messages include kind and reason. No library error
state persists between calls.

## Number types

The core computes exact integers or reports checked overflow. The ordinary
MATLAB API converts them to double, so integers above `flintmax` (2^53) can
round. Passing uint64 through the ordinary form also converts it to double;
retain exact integer words when bit preservation matters. The example uses
`%.12g` for small values only. Full real numeric arrays and logical arrays are
accepted. A `single` input is converted to double. The result is double.
For example, `single(16777217)` already lost a digit before the call.
Scalar functions expand scalar inputs to compatible array sizes.
Vector functions accept a row or column and return a column.
Prefix lengths and recurrence indices must be scalars.
Ordinary prefix lengths must fit the host size type and available array memory.
The exact replay interface limits each length to 16777216. Signed integer inputs range from
-2^127 through 2^127 - 2^74; these endpoints can be represented as doubles.
Use `flintmax` as the limit when each input integer must remain distinct.

## Accuracy

The library computes exact whole numbers or reports an overflow. The tests compare each result of every function with an exact reference value. They allow no tolerance.
The raw integer checks have largest error 0. The ordinary MATLAB and Octave calls convert results to double. Every integer through magnitude 2^53 survives this conversion exactly. Larger integers can round. The printed examples are also checked through these ordinary calls.

Not in this language: `factor`, `factor_u128`. Each returns lists of primes and exponents into caller buffers; the gateway has no form for these buffers. Use the C library for them.

## Release notes

Newest first. This language has no registry release yet.

- **Unreleased:** the 38 sequence functions and the `version` helper in `ricemath.sequences`, over the C library. Build them from a checkout.
- **Unreleased:** plain-language function sections and checked examples.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-sequences/issues).

## Technical notes

The function `prime_count` is not offered in MATLAB and Octave. Its work memory grows with the square root of x, and the gateway does not size it yet. Use the C library for it. The functions `zigzag`, `zigzag_u128`, `bernoulli` and `genocchi` are offered: the gateway makes their work memory from `n`, so you pass only `n`. The functions `motzkin`, `schroeder_large`, `schroeder_small`, `zigzag_work_len` and `prime_count_work_len` are offered.

### Local package details

The output directory's parent must exist, and its resolved path must be outside
the checkout. All staging and archive writes stay under that output directory;
staging is removed on return. The archive is
`ricemath-sequences-<version>.tar.gz`, with the version checked against
`Cargo.toml`. It includes `DESCRIPTION`, an `INDEX` generated from
`python3 -I tools/matlab/gen_mex.py --list`, both license files and `COPYING`,
the shared `.m` helper, generated package functions, and the supplied MEX file.
The package test redirects both package lists and installation prefixes into a
temporary directory in a separate Octave process and removes it on completion.

### Gateway and C exports

C error helpers `rm_sequences_error_kind` and `rm_sequences_error_kind_name`
are used internally; they have no public MATLAB function. The version helper
is listed above.

All numeric inputs and ordinary outputs are `double`; full real numeric and
logical inputs are converted to double before the call. Integers must be finite,
integral, and within the C argument's range. Scalar functions broadcast compatible
array shapes. Vector functions accept rows or columns and return columns;
prefix functions take a scalar term count. The wrapper allocates C buffers and
scratch storage. All values are dimensionless. Domains and overflow rules match
[the Rust function index](https://github.com/ricemath/ricemath-sequences/blob/main/README.md#function-index) and [the C API](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md).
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


### Replay and bits

The replay interface takes one struct with `slots`, a uint64 vector in the
numbered ABI format used by the native `fixture_results` example. It returns
raw uint64 result words, including low/high words for wide integers, without
converting integer results to double. Length slots use double bit patterns;
signed wide integers use two's complement. This form is intended for replay;
see [test_replay.m](https://github.com/ricemath/ricemath-sequences/blob/main/matlab/tests/test_replay.m) for encoding and decoding.
The gate compares every generated fixture record's exact result words, status,
and argument detail, without numeric tolerance.

### Lint and tests

MATLAB is not run by the gate because no MATLAB license is available there.
Running MATLAB `checkcode` and validating this build are owner steps (D54).
The Octave package builder uses Octave packaging utilities; MATLAB users use
`addpath` with the built gateway and the two source directories.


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

`test_user_page.m` extracts all 41 printed examples and compares their output through the binding.
`test_docs.m` checks every function name, the script text, and each output line;
a changed output line reports its line number. `test_pkg.m` builds, installs,
loads, calls, and uninstalls the temporary package with checkout binding paths
removed. Its cleanup removes temporary folders even on failure. Tests run in
under one minute. Allowed lint exception syntax is
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`; exceptions require a specific reason.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
