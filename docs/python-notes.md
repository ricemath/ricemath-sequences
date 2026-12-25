# pyrmathsequences: notes for Python users

## Number types

All inputs are integers.
An input can be an `int` or an object that has `__index__`.
A `float` raises `TypeError`.

```python
import pyrmathsequences as rs

try:
    rs.fibonacci(10.0)
except TypeError:
    print("TypeError")
```

## NaN and infinity

No function takes or returns a sequence value as a `float`.
Thus `float("nan")` and `float("inf")` raise `TypeError` as inputs.

## Fixed widths

Each input has a fixed-width Rust integer type.
A value outside that type raises the built-in `OverflowError`, for example a negative `n`.
A result that does not fit raises `SequencesOverflowError`.
Most unsigned results are `u64`, and transforms and exact recurrences use `i128`.

```python
import pyrmathsequences as rs

try:
    rs.fibonacci(-1)
except OverflowError:
    print("input outside the type")
try:
    rs.fibonacci(94)
except rs.SequencesOverflowError as error:
    print(error.kind_name)
```

## Sequences and buffers

A sequence input can be a list, a tuple, an `array.array` or a `memoryview`.
Each sequence result is a new `list`.
The package does not write into your objects.

```python
from array import array

import pyrmathsequences as rs

print(rs.binomial_transform((1, 1, 1), 3))
print(rs.binomial_transform(memoryview(array("q", [1, 1, 1])), 3))
```

## Output lengths

The arguments `out` and `work` are lengths, not buffers.
A transform returns at most as many items as its input has.

```python
import pyrmathsequences as rs

print(rs.fibonacci_into(5))
print(len(rs.binomial_transform([1, 1, 1], 8)))
```

## Absent results

`fibonacci_index`, `polygonal_index` and `guess_linear_recurrence` can return `None`.
`None` is a successful result, not an error.

```python
import pyrmathsequences as rs

print(rs.fibonacci_index(4))
```

## Errors

All library errors are subclasses of `SequencesError`.
Each class matches a C status kind, which is the low eight bits of `status`.

| Kind | Python class | Also a subclass of | Rust error |
|---|---|---|---|
| 1 | `InvalidInputError` | `ValueError` | `Error::InvalidInput` |
| 2 | `SequencesOverflowError` | `ArithmeticError` | `Error::Overflow` |
| 3 | `NoValueError` | `ArithmeticError` | `Error::NoValue` |
| 4 | `NullPointerError` | `ValueError` | none (null pointer in C) |
| 5 | `PanicError` | none | none (caught panic) |
| 6 | `UnknownError` | none | an unknown variant |

`LibraryNotFoundError` is a subclass of `OSError`, not of `SequencesError`.

```python
import pyrmathsequences as rs

try:
    rs.totient(0)
except rs.InvalidInputError as error:
    print(error.status, error.kind, error.name, error.reason)
```

## Keyword arguments

You can give each argument by position or by name.
No argument has a default value.

```python
import pyrmathsequences as rs

print(rs.binomial(n=10, k=3))
```

## Threads and the GIL

The pyo3 module releases the GIL during the calculation.
It converts the arguments and results while it holds the GIL.
The ctypes layer also releases the GIL during the C call.
Do not change an input sequence while a call copies it.

The source package holds the Rust sources and a Cargo lock file, and no built C library; the pyo3 module keeps the C functions, and the ctypes layer loads them from the module file when it finds no other library.
The free-threaded wheels use the build feature `free-threaded` (without `abi3`), because PyO3 does not support the free-threaded build below 3.14 and abi3 wheels cannot be used on it.
The module declares `gil_used = false` in that build, and the workflow job `freethreaded` tests it with four threads.

## The backend in use

An installed wheel uses the compiled pyo3 module.
The package uses the ctypes layer only when it cannot import that module.
Both give the same names, parameters, results and error classes.
The private attribute `_backend` shows the backend, and `None` means ctypes.

```python
import pyrmathsequences as rs

print(rs._backend)
```

## Differences from the Rust API

- Rust fills a slice that you give. Python takes a length and returns a list.
- For recurrence searches, Rust returns a count of written items. Python returns the coefficients.
- Many Rust functions can return `u64` or `u128`. Python uses `u64` for these results.
- Rust returns `Option` for an absent value. Python returns `None`.
- Rust returns `Result` for a failure. Python raises an exception.

## Version

`__version__` is the version of the Rust core, as a `str`.
