# pyrmathsequences

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type that you chose, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

Students, teachers, programmers and puzzle fans use it. Anyone who needs exact counting numbers can use it.

Example: `binomial(12, 5)` gives 792. This is the number of ways to pick 5 players from 12.

`pyrmathsequences` is the Python package of this library. You do not need to know Rust to use it.

## Install

Run this command:

```sh
pip install pyrmathsequences
```

The package needs Python 3.11 or later. The first release on PyPI is 0.1.1, from 2026-12-11.
There are wheel builds for these platforms:

- Linux (manylinux and musllinux), x86_64 and aarch64
- macOS, x86_64 and arm64
- Windows, x64

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows with Python 3.11 or later | wheels | on PyPI |
| Other systems that have Rust (for example FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | free-threaded wheels | built for each release that ends in .0.0; not on PyPI yet |

A wheel has no runtime dependency. Add this line to your program:

```python
import pyrmathsequences as rs
```

Read the [install guide](https://github.com/ricemath/ricemath-sequences/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-sequences/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-sequences/blob/main/docs/python-notes.md). The [Python guide](https://github.com/ricemath/ricemath-sequences/blob/main/docs/python.md) has the build from source and the technical details.

## Quick start

This program gets a result. It prints the 10th Fibonacci number and the first prime above 100:

```python
import pyrmathsequences as rs

print(rs.fibonacci(10))
print(rs.next_prime(100))
```

The example prints this output:
```text
55
101
```

This program shows an error. The 94th Fibonacci number is too big for 64 bits, so the call raises an exception:

```python
import pyrmathsequences as rs

try:
    rs.fibonacci(94)
except rs.SequencesOverflowError as error:
    print(error.kind_name)
```

The example prints this output:
```text
overflow
```

## Functions

These words are used below:

- **Sequence:** a list of numbers in a fixed order, for example 1, 1, 2, 3, 5, 8.
- **Term:** one number in a sequence. The first term has index 0, unless the text says "indexed from 1".
- **Index:** the place of a term in the sequence.
- **Prime number:** a whole number above 1 that only 1 and itself divide with no remainder.
- **Divisor:** a number that divides another number with no remainder. The divisors of 6 are 1, 2, 3 and 6.
- **Factorial:** the product of all whole numbers from 1 up to n. It is written n!.
- **Binomial coefficient:** the number of ways to pick k things from n things when the order does not matter.
- **Partition:** a way to write a number as a sum of smaller whole numbers. The order does not matter.
- **Recurrence:** a rule that gives each term from the terms before it.
- **Modulus:** the number that you divide by to get a remainder. "Modulo p" means "the remainder after division by p".
- **Overflow:** the answer is too big for the number type. The library returns an error and not a wrong number.
- **Transform:** a rule that turns one sequence into another sequence.
- **Buffer:** a list that you give to the function. The function writes its answer into it.

In Python, an argument named `out` or `work` is a whole number. It is the length of a buffer. You do not give a list. A function that gives a sequence returns a new list. Each input type has a limit. See [Number types](#number-types).

There are 43 functions. Click a name to go to its section:

| Group | Functions |
|---|---|
| Fibonacci and Lucas numbers | [`fibonacci`](#fibonacci), [`lucas`](#lucas), [`fibonacci_into`](#fibonacci_into), [`fibonacci_index`](#fibonacci_index) |
| Counting numbers | [`binomial`](#binomial), [`catalan`](#catalan), [`bell`](#bell), [`stirling2`](#stirling2), [`stirling1`](#stirling1) |
| Factorials and figurate numbers | [`factorial`](#factorial), [`double_factorial`](#double_factorial), [`subfactorial`](#subfactorial), [`polygonal`](#polygonal), [`pyramidal`](#pyramidal), [`polygonal_index`](#polygonal_index) |
| Partition numbers | [`partitions_into`](#partitions_into), [`distinct_partitions_into`](#distinct_partitions_into) |
| Prime numbers | [`is_prime`](#is_prime), [`is_prime_u128`](#is_prime_u128), [`factor`](#factor), [`factor_u128`](#factor_u128), [`radical`](#radical), [`abc_quality`](#abc_quality), [`next_prime`](#next_prime), [`prev_prime`](#prev_prime), [`primes_into`](#primes_into), [`nth_prime`](#nth_prime) |
| Divisors and multiplicative functions | [`totient`](#totient), [`mobius`](#mobius), [`divisor_count`](#divisor_count), [`divisor_sigma`](#divisor_sigma), [`omega`](#omega), [`big_omega`](#big_omega) |
| Transforms of sequences | [`binomial_transform`](#binomial_transform), [`inverse_binomial_transform`](#inverse_binomial_transform), [`mobius_transform`](#mobius_transform), [`inverse_mobius_transform`](#inverse_mobius_transform), [`euler_transform`](#euler_transform), [`inverse_euler_transform`](#inverse_euler_transform) |
| Recurrences | [`berlekamp_massey`](#berlekamp_massey), [`guess_linear_recurrence`](#guess_linear_recurrence), [`linear_recurrence_nth`](#linear_recurrence_nth), [`linear_recurrence_nth_mod`](#linear_recurrence_nth_mod) |

### `fibonacci`
**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.
- **Call:** `fibonacci(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The index. F(0) is 0. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. The Fibonacci number F(n).
- **Errors:**
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The result is above 2**64 - 1 (n above 93). Correct it: Use n of 93 or less.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.fibonacci(10))
```

The example prints this output:
```text
55
```

- **Method:** It adds the two previous terms, step by step, with checked arithmetic.
### `lucas`
**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.
- **Call:** `lucas(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The index. L(0) is 2. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. The Lucas number L(n).
- **Errors:**
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The exact answer does not fit in 64 bits. Correct it: Use a smaller input.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.lucas(10))
```

The example prints this output:
```text
123
```

- **Method:** It adds the two previous terms, step by step, with checked arithmetic.
### `fibonacci_into`
**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.
- **Call:** `fibonacci_into(out: int) -> list[int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `int` | terms | The number of terms to return. | 0 to 94 |

- **Result:** `list[int]`, unit: none. A new list of `out` terms. Item i is F(i).
- **Errors:**
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: A term does not fit in 64 bits (`out` above 94). Correct it: Use `out` of 94 or less.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.fibonacci_into(10))
```

The example prints this output:
```text
[0, 1, 1, 2, 3, 5, 8, 13, 21, 34]
```

- **Method:** It adds the two previous terms along the buffer.
### `fibonacci_index`
**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.
- **Call:** `fibonacci_index(x: int) -> int | None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `int` | none | The number to test. | 0 to 2**128 - 1 |

- **Result:** `int or None`, unit: none. The index n when x is F(n). `None` when x is not a Fibonacci number. `None` is not an error.
- **Errors:** This function gives no library error.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.fibonacci_index(55))
```

The example prints this output:
```text
10
```

- **Method:** It walks up the Fibonacci numbers until it reaches or passes x.
### `binomial`
**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.
- **Call:** `binomial(n: int, k: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number of things. | 0 to 2**64 - 1 |
| `k` | `int` | none | The number to pick. When k is more than n, the result is 0. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. The binomial coefficient C(n, k).
- **Errors:**
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The exact answer does not fit in 64 bits. Correct it: Use a smaller input.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.binomial(12, 5))
```

The example prints this output:
```text
792
```

- **Method:** It multiplies and divides in exact steps. Each step stays at or below the result.
### `catalan`
**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.
- **Call:** `catalan(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The index. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. The Catalan number C(n).
- **Errors:**
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The exact answer does not fit in 64 bits. Correct it: Use a smaller input.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.catalan(10))
```

The example prints this output:
```text
16796
```

- **Method:** It builds each term from the term before it with an exact division.
### `bell`
**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.
- **Call:** `bell(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The size of the set. A value of 64 or more always overflows. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. The Bell number B(n).
- **Errors:**
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The exact answer does not fit in 64 bits. Correct it: Use a smaller input.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.bell(10))
```

The example prints this output:
```text
115975
```

- **Method:** It builds a triangle of sums, row by row, and reads the last entry.
### `stirling2`
**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.
- **Call:** `stirling2(n: int, k: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number of things. | 0 to 65535 |
| `k` | `int` | none | The number of groups. When k is more than n, the result is 0. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. The Stirling number of the second kind S(n, k).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `n` is more than 65535. Correct it: Use `n` of 65535 or less.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The exact answer does not fit in 64 bits. Correct it: Use a smaller input.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.stirling2(5, 2))
```

The example prints this output:
```text
15
```

- **Method:** It updates a narrow band of values with an exact sum for each group.
### `stirling1`
**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.
- **Call:** `stirling1(n: int, k: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number of things. | 0 to 65535 |
| `k` | `int` | none | The number of cycles. When k is more than n, the result is 0. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. The unsigned Stirling number of the first kind c(n, k).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `n` is more than 65535. Correct it: Use `n` of 65535 or less.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The exact answer does not fit in 64 bits. Correct it: Use a smaller input.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.stirling1(5, 2))
```

The example prints this output:
```text
50
```

- **Method:** It updates a narrow band of values with an exact sum for each cycle.
### `factorial`
**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.
- **Call:** `factorial(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number to take the factorial of. 0! is 1. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. n!
- **Errors:**
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The result is above 2**64 - 1 (n above 20). Correct it: Use n of 20 or less.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.factorial(10))
```

The example prints this output:
```text
3628800
```

- **Method:** It multiplies the numbers from 2 up to n with checked arithmetic.
### `double_factorial`
**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.
- **Call:** `double_factorial(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number. 0!! is 1. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. n!!
- **Errors:**
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The exact answer does not fit in 64 bits. Correct it: Use a smaller input.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.double_factorial(9))
```

The example prints this output:
```text
945
```

- **Method:** It multiplies every second number with checked arithmetic.
### `subfactorial`
**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.
- **Call:** `subfactorial(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number of things. | 0 to 2**32 - 1 |

- **Result:** `int`, unit: none. The subfactorial !n: the number of ways to order n things so that none stays in its place.
- **Errors:**
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The exact answer does not fit in 64 bits. Correct it: Use a smaller input.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.subfactorial(5))
```

The example prints this output:
```text
44
```

- **Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.
### `polygonal`
**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.
- **Call:** `polygonal(s: int, n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `int` | sides | The number of sides of the polygon. | 3 to 2**32 - 1 |
| `n` | `int` | none | The index. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. The n-th s-gonal number.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `s` is less than 3. Correct it: Use `s` of 3 or more.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The exact answer does not fit in 64 bits. Correct it: Use a smaller input.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.polygonal(5, 10))
```

The example prints this output:
```text
145
```

- **Method:** It uses the closed formula for the sum of an arithmetic series.
### `pyramidal`
**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.
- **Call:** `pyramidal(s: int, n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `int` | sides | The number of sides of the polygon. | 3 to 2**32 - 1 |
| `n` | `int` | layers | The number of layers. Zero layers give 0. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. The s-gonal pyramidal number.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `s` is less than 3. Correct it: Use `s` of 3 or more.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The exact answer does not fit in 64 bits. Correct it: Use a smaller input.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.pyramidal(4, 5))
```

The example prints this output:
```text
55
```

- **Method:** It sums the polygon layers with an exact formula.
### `polygonal_index`
**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.
- **Call:** `polygonal_index(s: int, x: int) -> int | None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `int` | sides | The number of sides of the polygon. | 3 to 2**32 - 1 |
| `x` | `int` | none | The number to test. | 0 to 2**64 - 1 |

- **Result:** `int or None`, unit: none. The index n when x is the n-th s-gonal number. `None` when it is not. `None` is not an error.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `s` is less than 3. Correct it: Use `s` of 3 or more.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.polygonal_index(5, 35))
```

The example prints this output:
```text
5
```

- **Method:** It solves the polygon formula for n and checks the answer.
### `partitions_into`
**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.
- **Call:** `partitions_into(out: int) -> list[int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `int` | terms | The number of terms to return. The largest n is `out` - 1. | 0 to 417 |

- **Result:** `list[int]`, unit: none. A new list of `out` terms. Item n is p(n), the number of partitions of n.
- **Errors:**
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: A term does not fit in 64 bits (`out` above 417). Correct it: Use `out` of 417 or less.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.partitions_into(10))
```

The example prints this output:
```text
[1, 1, 2, 3, 5, 7, 11, 15, 22, 30]
```

- **Method:** It adds each part size in turn, with exact sums.
### `distinct_partitions_into`
**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.
- **Call:** `distinct_partitions_into(out: int) -> list[int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `int` | terms | The number of terms to return. | 0 to 792 |

- **Result:** `list[int]`, unit: none. A new list of `out` terms. Item n is q(n), the number of partitions of n into different parts.
- **Errors:**
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: A term does not fit in 64 bits (`out` above 792). Correct it: Use `out` of 792 or less.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.distinct_partitions_into(10))
```

The example prints this output:
```text
[1, 1, 1, 2, 2, 3, 4, 5, 6, 8]
```

- **Method:** It adds each part size in turn, in reverse order, with exact sums.
### `is_prime`
**In plain words:** Tells you if a number is prime. Use it to test one number quickly.
- **Call:** `is_prime(n: int) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number to test. Numbers below 2 are not prime. | 0 to 2**64 - 1 |

- **Result:** `bool`, unit: none. `True` when n is prime, `False` when not. The answer is exact for every input.
- **Errors:** This function gives no library error.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.is_prime(97))
```

The example prints this output:
```text
True
```

- **Method:** It uses a fixed test that is correct for every `u64`.
### `is_prime_u128`
**In plain words:** Tells you if a number up to 128 bits is prime. Use it for numbers that are too big for `is_prime`.
- **Call:** `is_prime_u128(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number to test. | 0 to 2**128 - 1 |

- **Result:** `int`, unit: none. 0 is composite, 1 is prime and 2 is probable prime. Below 2**64 the answer is exact. Above it, 2 means the Baillie-PSW test passed; no proof exists.
- **Errors:** This function gives no library error.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.is_prime_u128(2**127 - 1))
```

The example prints this output:
```text
2
```

- **Method:** It does trial division by small primes, then the Baillie-PSW test.
### `factor`
**In plain words:** Splits a number into its prime factors. Use it to see what a number is made of.
- **Call:** `factor(n: int) -> list[tuple[int, int]]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number to split. | 1 to 2**64 - 1 |

- **Result:** `list` of `(prime, exponent)` pairs, smallest prime first. The product of the powers is n.
- **Errors:** 
  - `InvalidInputError` (also a `ValueError`). Cause: `n` is 0. Correct it: Use `n` of 1 or more.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.factor(360))
```

The example prints this output:
```text
[(2, 3), (3, 2), (5, 1)]
```

- **Method:** It does trial division by small primes, then the rho method of Pollard with the cycle search of Brent.
### `factor_u128`
**In plain words:** Splits a number up to 128 bits into prime factors, with a limit on the work. Use it for big numbers.
- **Call:** `factor_u128(n: int, max_steps: int) -> tuple[list[tuple[int, int]], int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number to split. | 1 to 2**128 - 1 |
| `max_steps` | `int` | none | The most rho steps to spend. | 0 to 2**64 - 1 |

- **Result:** A tuple `(pairs, rest)`. `pairs` is a list of `(prime, exponent)`, smallest first. `rest` is the part that is not split: 1 when the work is complete. Factors above 2**64 are probable primes.
- **Errors:** 
  - `InvalidInputError` (also a `ValueError`). Cause: `n` is 0. Correct it: Use `n` of 1 or more.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.factor_u128(91, 1000))
```

The example prints this output:
```text
([(7, 1), (13, 1)], 1)
```

- **Method:** It does trial division, then the rho method of Pollard, and tests each part with Baillie-PSW.
### `radical`
**In plain words:** Gives the product of the distinct primes of a number. For 360 it is 2 * 3 * 5.
- **Call:** `radical(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number to reduce. | 1 to 2**64 - 1 |

- **Result:** `int`, unit: none. The radical of n.
- **Errors:** 
  - `InvalidInputError` (also a `ValueError`). Cause: `n` is 0. Correct it: Use `n` of 1 or more.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.radical(360))
```

The example prints this output:
```text
30
```

- **Method:** It factors n and multiplies the distinct primes.
### `abc_quality`
**In plain words:** Gives the quality of an abc triple: ln(c) divided by ln of the radical of a times b times c.
- **Call:** `abc_quality(a: int, b: int, c: int) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `int` | none | The first term. | 1 to 2**64 - 1 |
| `b` | `int` | none | The second term. | 1 to 2**64 - 1 |
| `c` | `int` | none | The sum a + b. | 1 to 2**64 - 1 |

- **Result:** `float`, unit: none. The quality, within a few ulp.
- **Errors:** 
  - `InvalidInputError` (also a `ValueError`). Cause: a, b or c is 0. Correct it: Use values of 1 or more.
- **Example:**
```python
import pyrmathsequences as rs

print(f"{rs.abc_quality(2, 3**10 * 109, 23**5):.6f}")
```

The example prints this output:
```text
1.629912
```

- **Method:** It factors a, b and c, forms the radical and divides the two logarithms.
### `next_prime`
**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.
- **Call:** `next_prime(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The start number. The result is above n, also when n is prime. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. The smallest prime above n.
- **Errors:**
  - `NoValueError` (also a `ArithmeticError`). Cause: No larger prime fits in 64 bits. The largest such prime is 18446744073709551557. Correct it: Use a smaller `n`.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.next_prime(100))
```

The example prints this output:
```text
101
```

- **Method:** It tests n+1, n+2 and so on until it finds a prime.
### `prev_prime`
**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.
- **Call:** `prev_prime(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The start number. The result is below n. | 0 to 2**64 - 1 |

- **Result:** `int`, unit: none. The largest prime below n.
- **Errors:**
  - `NoValueError` (also a `ArithmeticError`). Cause: `n` is 2 or less, and no prime exists below 2. Correct it: Use `n` of 3 or more.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.prev_prime(100))
```

The example prints this output:
```text
97
```

- **Method:** It tests n-1, n-2 and so on down until it finds a prime.
### `primes_into`
**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.
- **Call:** `primes_into(out: int) -> list[int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `int` | terms | The number of primes to return. It does not limit their size. | 0 or more |

- **Result:** `list[int]`, unit: none. A new list of `out` primes. Item 0 is 2.
- **Errors:** This function gives no library error.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.primes_into(10))
```

The example prints this output:
```text
[2, 3, 5, 7, 11, 13, 17, 19, 23, 29]
```

- **Method:** It walks the primes in order with a prime test.
### `nth_prime`
**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.
- **Call:** `nth_prime(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The place of the prime. The first prime is 2. | 1 to 2**32 - 1 |

- **Result:** `int`, unit: none. The n-th prime.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `n` is 0. Correct it: Use `n` of 1 or more.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The prime does not fit in 64 bits. Correct it: Use a smaller `n`.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.nth_prime(100))
```

The example prints this output:
```text
541
```

- **Method:** It walks the primes in order and counts them.
### `totient`
**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.
- **Call:** `totient(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number to study. | 1 to 2**64 - 1 |

- **Result:** `int`, unit: none. Euler's totient of n.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `n` is 0. Correct it: Use `n` of 1 or more.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.totient(36))
```

The example prints this output:
```text
12
```

- **Method:** It splits n into prime factors and applies the product formula.
### `mobius`
**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.
- **Call:** `mobius(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number to study. | 1 to 2**64 - 1 |

- **Result:** `int`, unit: none. The Moebius value: -1, 0 or 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `n` is 0. Correct it: Use `n` of 1 or more.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.mobius(30))
```

The example prints this output:
```text
-1
```

- **Method:** It splits n into prime factors and looks at their powers.
### `divisor_count`
**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.
- **Call:** `divisor_count(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number to study. | 1 to 2**64 - 1 |

- **Result:** `int`, unit: none. The number of divisors of n.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `n` is 0. Correct it: Use `n` of 1 or more.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.divisor_count(36))
```

The example prints this output:
```text
9
```

- **Method:** It splits n into prime factors and multiplies the powers plus 1.
### `divisor_sigma`
**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.
- **Call:** `divisor_sigma(k: int, n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `int` | none | The power. | 0 to 2**32 - 1 |
| `n` | `int` | none | The number to study. | 1 to 2**64 - 1 |

- **Result:** `int`, unit: none. The sum of d to the power k, over all divisors d of n.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `n` is 0. Correct it: Use `n` of 1 or more.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: The exact answer does not fit in 64 bits. Correct it: Use a smaller input.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.divisor_sigma(1, 36))
```

The example prints this output:
```text
91
```

- **Method:** It splits n into prime factors and multiplies the sum for each prime.
### `omega`
**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.
- **Call:** `omega(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number to study. | 1 to 2**64 - 1 |

- **Result:** `int`, unit: none. The number of different prime factors of n.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `n` is 0. Correct it: Use `n` of 1 or more.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.omega(360))
```

The example prints this output:
```text
3
```

- **Method:** It splits n into prime factors and counts them once each.
### `big_omega`
**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).
- **Call:** `big_omega(n: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number to study. | 1 to 2**64 - 1 |

- **Result:** `int`, unit: none. The number of prime factors of n, with repeats.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `n` is 0. Correct it: Use `n` of 1 or more.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.big_omega(360))
```

The example prints this output:
```text
6
```

- **Method:** It splits n into prime factors and adds the powers.
### `binomial_transform`
**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.
- **Call:** `binomial_transform(a: Sequence[int], out: int) -> list[int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | none | The input terms. | At most 128 terms; each term fits in 128 bits (signed) |
| `out` | `int` | terms | The number of terms to return. | At least `len(a)` |

- **Result:** `list[int]`, unit: none. A new list of the transformed terms.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `out` is less than `len(a)`, or the input has too many terms. Correct it: Check the lengths.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: A value or a step of the work does not fit in 128 bits. Correct it: Use smaller input values.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.binomial_transform([1, 2, 3, 4], 4))
```

The example prints this output:
```text
[1, 3, 8, 20]
```

- **Method:** It sums each term with its binomial weight, with checked arithmetic.
### `inverse_binomial_transform`
**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.
- **Call:** `inverse_binomial_transform(a: Sequence[int], out: int) -> list[int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | none | The input terms. | At most 128 terms; each term fits in 128 bits (signed) |
| `out` | `int` | terms | The number of terms to return. | At least `len(a)` |

- **Result:** `list[int]`, unit: none. A new list of the original terms.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `out` is less than `len(a)`, or the input has too many terms. Correct it: Check the lengths.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: A value or a step of the work does not fit in 128 bits. Correct it: Use smaller input values.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.inverse_binomial_transform([1, 3, 9, 27], 4))
```

The example prints this output:
```text
[1, 2, 4, 8]
```

- **Method:** It sums each term with its binomial weight and an alternating sign.
### `mobius_transform`
**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.
- **Call:** `mobius_transform(a: Sequence[int], out: int) -> list[int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | none | The input terms. | Any length; each term fits in 128 bits (signed) |
| `out` | `int` | terms | The number of terms to return. | At least `len(a)` |

- **Result:** `list[int]`, unit: none. A new list of the transformed terms. Item 0 is the first term (index 1).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `out` is less than `len(a)`. Correct it: Use `out` of `len(a)` or more.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: A value or a step of the work does not fit in 128 bits. Correct it: Use smaller input values.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.mobius_transform([1, 2, 3, 4, 5, 6], 6))
```

The example prints this output:
```text
[1, 1, 2, 2, 4, 2]
```

- **Method:** It sums each term with the Moebius value of the quotient.
### `inverse_mobius_transform`
**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.
- **Call:** `inverse_mobius_transform(a: Sequence[int], out: int) -> list[int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | none | The input terms. | Any length; each term fits in 128 bits (signed) |
| `out` | `int` | terms | The number of terms to return. | At least `len(a)` |

- **Result:** `list[int]`, unit: none. A new list of the summed terms. Item 0 is the first term (index 1).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `out` is less than `len(a)`. Correct it: Use `out` of `len(a)` or more.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: A value or a step of the work does not fit in 128 bits. Correct it: Use smaller input values.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.inverse_mobius_transform([1, 1, 1, 1, 1, 1], 6))
```

The example prints this output:
```text
[1, 2, 2, 3, 2, 4]
```

- **Method:** It adds the terms at every divisor of each place.
### `euler_transform`
**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.
- **Call:** `euler_transform(a: Sequence[int], out: int, work: int) -> list[int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | none | The input terms, indexed from 1. | Any length; each term fits in 128 bits (signed) |
| `out` | `int` | terms | The number of terms to return. | At least `len(a)` |
| `work` | `int` | places | The length of a scratch list that the library uses. Its content is not returned. | At least `len(a)` |

- **Result:** `list[int]`, unit: none. A new list of the transformed terms. Item 0 is the first term (index 1).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `out` or `work` is less than `len(a)`. Correct it: Make both at least `len(a)`.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: A value or a step of the work does not fit in 128 bits. Correct it: Use smaller input values.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.euler_transform([1, 1, 1, 1, 1, 1], 6, 6))
```

The example prints this output:
```text
[1, 2, 3, 5, 7, 11]
```

- **Method:** It builds the output with a sum over divisors and an exact division.
### `inverse_euler_transform`
**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.
- **Call:** `inverse_euler_transform(b: Sequence[int], out: int, work: int) -> list[int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `Sequence[int]` | none | The input terms, indexed from 1. | Any length; each term fits in 128 bits (signed) |
| `out` | `int` | terms | The number of terms to return. | At least `len(b)` |
| `work` | `int` | places | The length of a scratch list that the library uses. Its content is not returned. | At least `len(b)` |

- **Result:** `list[int]`, unit: none. A new list of the recovered terms. Item 0 is the first term (index 1).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `out` or `work` is less than `len(b)`. Correct it: Make both at least `len(b)`.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: A value or a step of the work does not fit in 128 bits. Correct it: Use smaller input values.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.inverse_euler_transform([1, 2, 4, 8, 14, 24], 6, 6))
```

The example prints this output:
```text
[1, 1, 2, 3, 4, 3]
```

- **Method:** It solves for each term in turn with exact arithmetic.
### `berlekamp_massey`
**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.
- **Call:** `berlekamp_massey(seq: Sequence[int], p: int, out: int, work: int) -> list[int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `Sequence[int]` | none | The input terms. | Each term from 0 to below `p` |
| `p` | `int` | none | The modulus. It must be prime. | 2 to 2**64 - 1 |
| `out` | `int` | places | The length of the result list. | At least `len(seq)` |
| `work` | `int` | places | The length of a scratch list that the library uses. Its content is not returned. | At least `2 * len(seq) + 2` |

- **Result:** `list[int]`, unit: none. The coefficients of the shortest recurrence rule that makes `seq`, modulo `p`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `p` is not prime, a term is `p` or more, or a length is too small. Correct it: Check `p`, the terms and the lengths.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.berlekamp_massey([1, 1, 2, 3, 5, 8, 13, 21], 101, 8, 18))
```

The example prints this output:
```text
[1, 1]
```

- **Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.
### `guess_linear_recurrence`
**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.
- **Call:** `guess_linear_recurrence(seq: Sequence[int], out: int, work: int) -> list[int] | None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `Sequence[int]` | none | The input terms. | Each term fits in 128 bits (signed) |
| `out` | `int` | places | The length of the result buffer. | At least `len(seq)` |
| `work` | `int` | places | The length of a scratch list that the library uses. Its content is not returned. | At least `5 * len(seq) + 2` |

- **Result:** `list[int] or None`, unit: none. The coefficients (the one for the previous term first) of a rule of length L when 2 * L is at most `len(seq)`. `None` when no such rule exists. `None` is not an error.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `out` or `work` is too small. Correct it: Check the lengths.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: A value or a step of the work does not fit in 128 bits. Correct it: Use smaller input values.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.guess_linear_recurrence([1, 1, 2, 3, 5, 8, 13, 21], 8, 42))
```

The example prints this output:
```text
[1, 1]
```

- **Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.
### `linear_recurrence_nth`
**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.
- **Call:** `linear_recurrence_nth(coeffs: Sequence[int], init: Sequence[int], n: int, work: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `Sequence[int]` | none | The coefficients, the one for the previous term first. | At least 1 item; each fits in 128 bits (signed) |
| `init` | `Sequence[int]` | none | The first terms. | Same length as `coeffs` |
| `n` | `int` | none | The index of the term. A large n is slow, because it takes n steps. | 0 to 2**64 - 1 |
| `work` | `int` | places | The length of a scratch list that the library uses. Its content is not returned. | At least `len(coeffs)` |

- **Result:** `int`, unit: none. The exact term a(n).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `coeffs` is empty, `init` has another length, or `work` is too short. Correct it: Check the lengths.
  - `SequencesOverflowError` (also a `ArithmeticError`). Cause: A value or a step of the work does not fit in 128 bits. Correct it: Use smaller input values.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.linear_recurrence_nth([1, 1], [0, 1], 30, 2))
```

The example prints this output:
```text
832040
```

- **Method:** It runs the rule n times with checked arithmetic.
### `linear_recurrence_nth_mod`
**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.
- **Call:** `linear_recurrence_nth_mod(coeffs: Sequence[int], init: Sequence[int], n: int, p: int, work: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `Sequence[int]` | none | The coefficients, the one for the previous term first. | At least 1 item; each below `p` |
| `init` | `Sequence[int]` | none | The first terms. | Same length as `coeffs`; each below `p` |
| `n` | `int` | none | The index of the term. | 0 to 2**64 - 1 |
| `p` | `int` | none | The modulus. | 2 to 2**64 - 1 |
| `work` | `int` | places | The length of a scratch list that the library uses. Its content is not returned. | At least `4 * len(coeffs)` |

- **Result:** `int`, unit: none. The term a(n) modulo `p`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `p` is less than 2, `coeffs` is empty, a value is `p` or more, `init` has another length, or `work` is too short. Correct it: Check `p`, the values and the lengths.
- **Example:**
```python
import pyrmathsequences as rs

print(rs.linear_recurrence_nth_mod([1, 1], [0, 1], 1000, 1000003, 8))
```

The example prints this output:
```text
369829
```

- **Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

**Not wrapped yet.** The C library has the Motzkin, Schroeder, zigzag, Bernoulli and Genocchi numbers and the prime count. This package does not wrap them yet, because each one needs a caller work buffer of wide integers. Use the C library for them. The functions are: `rm_sequences_motzkin`, `rm_sequences_motzkin_u128`, `rm_sequences_schroeder_large`, `rm_sequences_schroeder_large_u128`, `rm_sequences_schroeder_small`, `rm_sequences_schroeder_small_u128`, `rm_sequences_zigzag`, `rm_sequences_zigzag_u128`, `rm_sequences_zigzag_work_len`, `rm_sequences_bernoulli`, `rm_sequences_genocchi`, `rm_sequences_prime_count`, `rm_sequences_prime_count_work_len`.

## Errors

Each library error is an exception. All of them come from `SequencesError`, except `LibraryNotFoundError`.

| Class | Also | Cause |
|---|---|---|
| `InvalidInputError` | `ValueError` | The input is outside its domain, or a buffer length is too small |
| `SequencesOverflowError` | `ArithmeticError` | A result or a step of the work does not fit its number type |
| `NoValueError` | `ArithmeticError` | The answer does not exist, for example `prev_prime(2)` |
| `NullPointerError` | `ValueError` | The library got a null pointer |
| `PanicError` | none | The library caught an internal fault |
| `UnknownError` | none | The library gave an unknown error |
| `LibraryNotFoundError` | `OSError` | The compiled library is missing |

These attributes of `SequencesError` tell you what went wrong:

- `kind_name`: a short name, for example `overflow`, `no_value` or `invalid_input`.
- `name`: the name of the argument that is wrong. It can be empty.
- `reason`: a sentence that says why.
- `position`: the place of the wrong item, or `None`.

This program catches the errors of one call and prints these attributes:

```python
import pyrmathsequences as rs

try:
    rs.totient(0)
except rs.InvalidInputError as error:
    print(error.kind_name, error.name, error.reason, error.position)
try:
    rs.prev_prime(2)
except rs.NoValueError as error:
    print(error.kind_name, error.reason)
```

The example prints this output:
```text
invalid_input n must be positive 0
no_value no prime below n
```

Python raises its own errors too. A wrong argument type raises `TypeError`. An `int` that is negative or too big for its type raises `OverflowError`.

## Number types

- Give integer arguments as `int`. Give input sequences as lists or tuples of `int`.
- Most results are unsigned and must fit in 64 bits. For example, `fibonacci` works up to n = 93.
- Transforms and exact recurrences use signed 128-bit values.
- `fibonacci_index`, `is_prime_u128` and `factor_u128` accept an input up to 128 bits.
- `abc_quality` gives a `float`. It is the only function that does.
- A sequence result is a new `list` of `int`. Results are never floating-point numbers.
- A result that does not fit gives `SequencesOverflowError`. The library never gives a wrong number.
- `polygonal_index`, `fibonacci_index` and `guess_linear_recurrence` can return `None`. `None` is a result, not an error.
- All values are dimensionless counts or indexes. No function has a unit.

## Accuracy

Every successful result is exact. The checks compare whole numbers, so no error tolerance exists. The largest error is 0.

The checks compare each result with exact definitions, and they compare some results with a second program, sympy. These checks are not a proof for all inputs. Read the [validation report](https://github.com/ricemath/ricemath-sequences/blob/main/docs/validation-report.json).

The prime functions `is_prime_u128`, `factor`, `factor_u128`, `radical` and `abc_quality` are offered. They use the C library or the pyo3 module with the same results.

## Release notes

Newest first. Only changes that a Python user can see are here. The [full change list](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md) has all the changes.

### 0.1.2 (2026-12-14)

- The page of each language gives plain words for each function. This page has a section for each function, with inputs, result, errors and an example.

### 0.1.1 (2026-12-11)

- First release on PyPI as `pyrmathsequences`.
- A `ctypes` package for all 43 sequence functions. The results are exact.
- A checked example in the [Python guide](https://github.com/ricemath/ricemath-sequences/blob/main/docs/python.md).

## Help

Found a fault or have a question? Open an issue on the [issues page](https://github.com/ricemath/ricemath-sequences/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
