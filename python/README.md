# pyrmathsequences

`pyrmathsequences` calculates exact integer sequences, primes, sequence transforms and linear recurrences.
It is for engineers and scientists who use Python.
It uses counting recurrences, Miller-Rabin primality tests, Berlekamp-Massey analysis and Fiduccia's method.

## Install

Run this command:

```sh
pip install pyrmathsequences
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
There are wheel builds for these platforms:

- Linux (manylinux and musllinux), x86_64 and aarch64
- macOS, x86_64 and arm64
- Windows, x64

A wheel has no runtime dependency.
Read the [install guide](https://github.com/ricemath/ricemath-sequences/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-sequences/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-sequences/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathsequences as rs

print(rs.fibonacci(10))
print(rs.next_prime(100))
print(rs.partitions_into(8))
print(rs.binomial_transform([1, 1, 1], 3))
try:
    rs.fibonacci(94)
except rs.SequencesOverflowError as error:
    print(error.kind_name)
```

The example prints this output:

```text
55
101
[1, 1, 2, 3, 5, 7, 11, 15]
[1, 2, 4]
overflow
```

## What you can calculate

All inputs and outputs are dimensionless integers.

- Fibonacci and Lucas numbers: `fibonacci`, `lucas`, `fibonacci_into` (prefix), `fibonacci_index` (membership).
- Counting numbers: `binomial`, `catalan`, `bell`, `stirling1` (unsigned), `stirling2`.
- Factorials: `factorial`, `double_factorial`, `subfactorial` (derangements).
- Figurate numbers: `polygonal`, `pyramidal`, `polygonal_index` (membership).
- Integer partitions: `partitions_into`, `distinct_partitions_into` (distinct parts).
- Primes: `is_prime`, `next_prime`, `prev_prime`, `primes_into` (first primes), `nth_prime`.
- Number theory: `totient`, `mobius`, `divisor_count`, `divisor_sigma`, `omega`, `big_omega`.
- Transforms: `binomial_transform`, `mobius_transform`, `euler_transform`.
- Inverse transforms: `inverse_binomial_transform`, `inverse_mobius_transform`, `inverse_euler_transform`.
- Linear recurrences: `berlekamp_massey`, `guess_linear_recurrence`.
- Recurrence terms: `linear_recurrence_nth` (exact), `linear_recurrence_nth_mod` (modulo p).

Arguments with the name `out` or `work` are buffer lengths.
Functions that give a sequence return a new list.
The [Python document](https://github.com/ricemath/ricemath-sequences/blob/main/docs/python.md) tells you about each function.

## Errors and number types

Give integer arguments as `int`.
Give input sequences as sequences of integers.
Generic unsigned results must fit in 64 bits (u64).
For example, `fibonacci` has results up to n = 93.
Transforms and exact recurrences use signed 128-bit integers (i128).
`fibonacci_index` accepts an input up to 128 bits (u128).
Sequence results are never floating-point numbers.

A wrong argument type can raise `TypeError`.
An integer outside its fixed-width input type raises `OverflowError`.
The package also has these exception classes:

| Class | Cause |
|---|---|
| `SequencesError` | Base class for errors from the compiled library |
| `InvalidInputError` | Domain error or buffer-length error; also a `ValueError` |
| `SequencesOverflowError` | A result or necessary intermediate value does not fit; also an `ArithmeticError` |
| `NoValueError` | There is no value, for example `prev_prime(2)`; also an `ArithmeticError` |
| `NullPointerError` | Null pointer; also a `ValueError` |
| `PanicError` | The library caught an internal panic |
| `UnknownError` | The library gave an unknown error |
| `LibraryNotFoundError` | The shared C library of the fallback layer is missing; an `OSError` |

`polygonal_index`, `fibonacci_index` and `guess_linear_recurrence` can return `None`.
`None` is a successful result.

## Accuracy

Every successful result is exact.
The checks use integer equality, not an error tolerance.
They compare results with exact definitions, and they compare some results with sympy.
These checks are not a proof for all inputs.
Read the [validation report](https://github.com/ricemath/ricemath-sequences/blob/main/docs/validation-report.json).

## Rust core

The package calls the Rust crate [`ricemath-sequences`](https://crates.io/crates/ricemath-sequences).

## Licence

`MIT OR Apache-2.0`
