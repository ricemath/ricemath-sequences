# ricemath-sequences, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#vb)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type that you chose, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

Students, teachers, programmers and puzzle fans use it. Anyone who needs exact counting numbers can use it.

Example: `binomial(12, 5)` gives 792. This is the number of ways to pick 5 players from 12.

This page is for the C library. It has 38 sequence functions and 3 helper functions. Each function has a name that starts with `rm_sequences_`. The library has no formula of its own: it is a thin C layer over the same code that the Rust crate uses. The header also works in C++ (C++11 or later) through `extern "C"`.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout:

- You need a Rust toolchain and a C99 compiler with native `__int128` support (for example GCC or Clang). A compiler without `__int128` cannot use this library.
- The commands below are for Linux. The libraries and your program must use the same architecture.
- Import line: `#include "ricemath_sequences.h"` (the header is in `capi/include/`).
From the checkout root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-sequences-capi
```

Both commands use a C99 compiler with native `__int128` support
(for example GCC or Clang). The header exposes that extension as
`rm_sequences_u128` and `rm_sequences_i128`; a compiler without it cannot use
this ABI. Libraries and the application must target the same architecture.

Static linking (the Rust archive still needs the system libraries shown):

```sh
mkdir -p target/capi
cc -std=c99 -I capi/include capi/examples/example.c \
  target/release/libricemath_sequences_capi.a -ldl -lpthread -lm \
  -o target/capi/example-static
target/capi/example-static
```

Shared linking, with a runtime search path relative to the executable:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  -L target/release -lricemath_sequences_capi \
  -Wl,-rpath,'$ORIGIN/../release' -o target/capi/example-shared
target/capi/example-shared
```

On Linux the shared library is `target/release/libricemath_sequences_capi.so`.
Keep it at the runtime search path, or set the loader's search path for your
installation. These commands describe the Linux layout checked by the gate.

## Quick start

A complete program that gets a result. It prints the number of ways to pick 5 cards from 52.

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sequences.h"

int main(void) {
  uint64_t out;
  int32_t rc = rm_sequences_binomial(52, 5, &out, NULL);
  if (rc != RM_SEQUENCES_OK) return 1;
  printf("%" PRIu64 "\n", out);
  return 0;
}
```

```text
2598960
```

A complete program that shows an error. The total of 0 is not allowed, so the call returns an error code. The program decodes the code and reads the detail.

```c
#include <stdio.h>
#include "ricemath_sequences.h"

int main(void) {
  uint64_t out;
  RmSequencesErrorDetail detail;
  int32_t rc = rm_sequences_totient(0, &out, &detail);
  if (rc != RM_SEQUENCES_OK) {
    printf("kind=%d name=%s\n", (int)rm_sequences_error_kind(rc), rm_sequences_error_kind_name(rc));
    printf("field=%s reason=%s\n", detail.field, detail.reason);
    return 0;
  }
  return 1;
}
```

```text
kind=1 name=invalid_input
field=n reason=must be positive
```

[The C99 program](../capi/examples/example.c) calls five modules, checks status
before printing each result with `%.15g`, and reports an invalid input with its
full code, kind, name, zero-based parameter position and detail text.
`tools/gate.sh` links it statically and dynamically and compares both runs with
the following captured output. The comparison also requires a nonempty block.

<!-- expected output of capi/examples/example.c -->
```text
fibonacci(10) = 55
binomial(10, 3) = 120
factorial(6) = 720
totient(36) = 12
next_prime(100) = 101
totient(0): code=257 kind=1 name=invalid_input position=0 field=n reason=must be positive
```

## Functions

Each function returns an `int32_t` status. 0 (`RM_SEQUENCES_OK`) means success. The final argument of every sequence function is `RmSequencesErrorDetail *detail`, and it may be `NULL`. The result goes through a pointer that you give. Each example below is the body of `main` after these lines:

```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_sequences.h"
```

The text block after each example is the real printed result.

| C function | What it gives |
|---|---|
| [`rm_sequences_fibonacci`](#fibonacci-rm_sequences_fibonacci) | Tells you the n-th Fibonacci number. |
| [`rm_sequences_lucas`](#lucas-rm_sequences_lucas) | Tells you the n-th Lucas number. |
| [`rm_sequences_fibonacci_into`](#fibonacci_into-rm_sequences_fibonacci_into) | Fills a list with the first Fibonacci numbers. |
| [`rm_sequences_fibonacci_index`](#fibonacci_index-rm_sequences_fibonacci_index) | Tells you if a number is a Fibonacci number, and which one. |
| [`rm_sequences_binomial`](#binomial-rm_sequences_binomial) | Tells you how many ways exist to pick k things from n things when the order does not matter. |
| [`rm_sequences_catalan`](#catalan-rm_sequences_catalan) | Tells you the n-th Catalan number. |
| [`rm_sequences_bell`](#bell-rm_sequences_bell) | Tells you how many ways exist to split a set of n things into groups. |
| [`rm_sequences_stirling2`](#stirling2-rm_sequences_stirling2) | Tells you how many ways exist to split n things into exactly k non-empty groups. |
| [`rm_sequences_stirling1`](#stirling1-rm_sequences_stirling1) | Tells you how many ways exist to seat n people at k round tables. |
| [`rm_sequences_factorial`](#factorial-rm_sequences_factorial) | Tells you the product of all whole numbers from 1 up to n. |
| [`rm_sequences_double_factorial`](#double_factorial-rm_sequences_double_factorial) | Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. |
| [`rm_sequences_subfactorial`](#subfactorial-rm_sequences_subfactorial) | Tells you how many ways exist to put n things in a new order so that none stays in its old place. |
| [`rm_sequences_polygonal`](#polygonal-rm_sequences_polygonal) | Tells you the n-th number of a polygon family. |
| [`rm_sequences_pyramidal`](#pyramidal-rm_sequences_pyramidal) | Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. |
| [`rm_sequences_polygonal_index`](#polygonal_index-rm_sequences_polygonal_index) | Tells you if a number is a polygon number for a given number of sides, and which one. |
| [`rm_sequences_partitions_into`](#partitions_into-rm_sequences_partitions_into) | Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. |
| [`rm_sequences_distinct_partitions_into`](#distinct_partitions_into-rm_sequences_distinct_partitions_into) | Fills a list with the number of ways to write each whole number as a sum of different whole numbers. |
| [`rm_sequences_is_prime`](#is_prime-rm_sequences_is_prime) | Tells you if a number is prime. |
| [`rm_sequences_next_prime`](#next_prime-rm_sequences_next_prime) | Tells you the first prime above a number. |
| [`rm_sequences_prev_prime`](#prev_prime-rm_sequences_prev_prime) | Tells you the last prime below a number. |
| [`rm_sequences_primes_into`](#primes_into-rm_sequences_primes_into) | Fills a list with the first primes in order. |
| [`rm_sequences_nth_prime`](#nth_prime-rm_sequences_nth_prime) | Tells you the n-th prime. |
| [`rm_sequences_totient`](#totient-rm_sequences_totient) | Tells you how many numbers from 1 to n share no factor with n. |
| [`rm_sequences_mobius`](#mobius-rm_sequences_mobius) | Tells you 0 if a square divides n. |
| [`rm_sequences_divisor_count`](#divisor_count-rm_sequences_divisor_count) | Tells you how many numbers divide n with no remainder. |
| [`rm_sequences_divisor_sigma`](#divisor_sigma-rm_sequences_divisor_sigma) | Tells you the sum of the k-th powers of all divisors of n. |
| [`rm_sequences_omega`](#omega-rm_sequences_omega) | Tells you how many different primes divide n. |
| [`rm_sequences_big_omega`](#big_omega-rm_sequences_big_omega) | Tells you how many prime factors n has when you count repeats. |
| [`rm_sequences_binomial_transform`](#binomial_transform-rm_sequences_binomial_transform) | Turns one list of numbers into another with binomial weights. |
| [`rm_sequences_inverse_binomial_transform`](#inverse_binomial_transform-rm_sequences_inverse_binomial_transform) | Undoes the binomial transform. |
| [`rm_sequences_mobius_transform`](#mobius_transform-rm_sequences_mobius_transform) | Turns a list into a new list by a signed sum over the divisors of each place. |
| [`rm_sequences_inverse_mobius_transform`](#inverse_mobius_transform-rm_sequences_inverse_mobius_transform) | Turns a list into a new list by adding the terms at the divisors of each place. |
| [`rm_sequences_euler_transform`](#euler_transform-rm_sequences_euler_transform) | Turns a list of counts into the list of counts of the whole. |
| [`rm_sequences_inverse_euler_transform`](#inverse_euler_transform-rm_sequences_inverse_euler_transform) | Undoes the Euler transform. |
| [`rm_sequences_berlekamp_massey`](#berlekamp_massey-rm_sequences_berlekamp_massey) | Finds the shortest rule that makes a list of remainders. |
| [`rm_sequences_guess_linear_recurrence`](#guess_linear_recurrence-rm_sequences_guess_linear_recurrence) | Guesses a rule with whole-number coefficients that makes a list of whole numbers. |
| [`rm_sequences_linear_recurrence_nth`](#linear_recurrence_nth-rm_sequences_linear_recurrence_nth) | Tells you the n-th term of a sequence that follows a rule on its earlier terms. |
| [`rm_sequences_linear_recurrence_nth_mod`](#linear_recurrence_nth_mod-rm_sequences_linear_recurrence_nth_mod) | Tells you the remainder of the n-th term of a sequence that follows a rule. |

The 3 helper functions are in the section Errors.

### `fibonacci` (`rm_sequences_fibonacci`)

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Call:**

```c
int32_t rm_sequences_fibonacci(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | The index | a whole number from 0 up. Counting starts at 0, so F(0) is 0 and F(1) is 1. The result must fit 64 bits (up to n = 93). |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The Fibonacci number F(n). The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_fibonacci(90, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
2880067194370816120
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `lucas` (`rm_sequences_lucas`)

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Call:**

```c
int32_t rm_sequences_lucas(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | The index | a whole number from 0 up. L(0) is 2 and L(1) is 1. The result must fit 64 bits. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The Lucas number L(n). The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_lucas(10, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
123
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `fibonacci_into` (`rm_sequences_fibonacci_into`)

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Call:**

```c
int32_t rm_sequences_fibonacci_into(uint64_t * out, size_t out_len, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `uint64_t *` | elements | The array that receives the terms. The caller owns it. | Not `NULL`, even for length 0. |
| `out_len` | `size_t` | elements | Number of elements of `out`. | 0 to 94 |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `out[i]` holds F(i) for each place i. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out[10];
int32_t rc = rm_sequences_fibonacci_into(out, 10, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
for (size_t i = 0; i < 10; i++) printf("%s%" PRIu64, i ? " " : "", out[i]);
printf("\n");
```

```text
0 1 1 2 3 5 8 13 21 34
```

**Method:** It adds the two previous terms along the buffer.

### `fibonacci_index` (`rm_sequences_fibonacci_index`)

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Call:**

```c
int32_t rm_sequences_fibonacci_index(rm_sequences_u128 x, uint32_t * out, int32_t * found, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `rm_sequences_u128` | none | Any a 128-bit unsigned number value | 0 or more. |
| `out` | `uint32_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `found` | `int32_t *` | none | The function writes 1 when the answer exists and 0 when it does not. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `Some(n)` when x is the Fibonacci number F(n), and `None` otherwise. The function writes it through: `out` (`uint32_t *`), `found` (`int32_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| none | This function gives no library error for a valid call. | Nothing. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
rm_sequences_u128 x = 144;
uint32_t out;
int32_t found;
int32_t rc = rm_sequences_fibonacci_index(x, &out, &found, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
if (found) printf("%" PRIu32 "\n", out); else printf("none\n");
```

```text
12
```

**Method:** It walks up the Fibonacci numbers until it reaches or passes x.

### `binomial` (`rm_sequences_binomial`)

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Call:**

```c
int32_t rm_sequences_binomial(uint64_t n, uint64_t k, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | The number of things | 0 to 18446744073709551615. |
| `k` | `uint64_t` | none | The number to pick | 0 to 18446744073709551615. When k is more than n, the answer is 0. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The binomial coefficient C(n, k). The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_binomial(52, 5, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
2598960
```

**Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

### `catalan` (`rm_sequences_catalan`)

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Call:**

```c
int32_t rm_sequences_catalan(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | a whole number from 0 up. Values above 1000 always overflow. | none beyond the type. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The Catalan number C(n). The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_catalan(10, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
16796
```

**Method:** It builds each term from the term before it with an exact division.

### `bell` (`rm_sequences_bell`)

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Call:**

```c
int32_t rm_sequences_bell(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | The size of the set | a whole number. Values of 64 or more always overflow. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The Bell number B(n). The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_bell(10, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
115975
```

**Method:** It builds a triangle of sums, row by row, and reads the last entry.

### `stirling2` (`rm_sequences_stirling2`)

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Call:**

```c
int32_t rm_sequences_stirling2(uint32_t n, uint32_t k, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | The number of things | 0 to 65535. |
| `k` | `uint32_t` | none | The number of groups | a whole number. When k is more than n, the answer is 0. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The Stirling number of the second kind S(n, k). The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `n` is more than 65535. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_stirling2(10, 3, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
9330
```

**Method:** It updates a narrow band of values with an exact sum for each group.

### `stirling1` (`rm_sequences_stirling1`)

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Call:**

```c
int32_t rm_sequences_stirling1(uint32_t n, uint32_t k, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | The number of things | 0 to 65535. |
| `k` | `uint32_t` | none | The number of cycles | a whole number. When k is more than n, the answer is 0. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The unsigned Stirling number of the first kind c(n, k). The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `n` is more than 65535. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_stirling1(10, 3, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
1172700
```

**Method:** It updates a narrow band of values with an exact sum for each cycle.

### `factorial` (`rm_sequences_factorial`)

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Call:**

```c
int32_t rm_sequences_factorial(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | a whole number from 0 up. 0! is 1. The last fit is 20!. | none beyond the type. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. n! The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_factorial(10, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
3628800
```

**Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

### `double_factorial` (`rm_sequences_double_factorial`)

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Call:**

```c
int32_t rm_sequences_double_factorial(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | a whole number from 0 up. 0!! is 1. | none beyond the type. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. n!! The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_double_factorial(9, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
945
```

**Method:** It multiplies every second number with checked arithmetic.

### `subfactorial` (`rm_sequences_subfactorial`)

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Call:**

```c
int32_t rm_sequences_subfactorial(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | a whole number from 0 to 4294967295. | none beyond the type. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The subfactorial !n. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_subfactorial(10, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
1334961
```

**Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

### `polygonal` (`rm_sequences_polygonal`)

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Call:**

```c
int32_t rm_sequences_polygonal(uint32_t s, uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint32_t` | none | The number of sides | 3 to 4294967295. |
| `n` | `uint64_t` | none | The index | 0 to 18446744073709551615. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The n-th s-gonal number. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `s` is less than 3. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_polygonal(5, 10, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
145
```

**Method:** It uses the closed formula for the sum of an arithmetic series.

### `pyramidal` (`rm_sequences_pyramidal`)

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Call:**

```c
int32_t rm_sequences_pyramidal(uint32_t s, uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint32_t` | none | The number of sides | 3 to 4294967295. |
| `n` | `uint64_t` | none | The number of layers | 0 to 18446744073709551615. Zero layers give 0. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The s-gonal pyramidal number. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `s` is less than 3. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_pyramidal(3, 10, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
220
```

**Method:** It sums the polygon layers with an exact formula.

### `polygonal_index` (`rm_sequences_polygonal_index`)

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Call:**

```c
int32_t rm_sequences_polygonal_index(uint32_t s, uint64_t x, uint64_t * out, int32_t * found, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint32_t` | none | The number of sides | 3 to 4294967295. |
| `x` | `uint64_t` | none | The number to test | 0 to 18446744073709551615. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `found` | `int32_t *` | none | The function writes 1 when the answer exists and 0 when it does not. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `Some(n)` when x is the n-th s-gonal number, and `None` otherwise. The function writes it through: `out` (`uint64_t *`), `found` (`int32_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `s` is less than 3. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t found;
int32_t rc = rm_sequences_polygonal_index(3, 55, &out, &found, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
if (found) printf("%" PRIu64 "\n", out); else printf("none\n");
```

```text
10
```

**Method:** It solves the polygon formula for n and checks the answer.

### `partitions_into` (`rm_sequences_partitions_into`)

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Call:**

```c
int32_t rm_sequences_partitions_into(uint64_t * out, size_t out_len, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `uint64_t *` | elements | The array that receives the terms. The caller owns it. | Not `NULL`, even for length 0. |
| `out_len` | `size_t` | elements | Number of elements of `out`. | 0 to 417 |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `out[n]` holds p(n), the number of partitions of n. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out[10];
int32_t rc = rm_sequences_partitions_into(out, 10, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
for (size_t i = 0; i < 10; i++) printf("%s%" PRIu64, i ? " " : "", out[i]);
printf("\n");
```

```text
1 1 2 3 5 7 11 15 22 30
```

**Method:** It adds each part size in turn, with exact sums.

### `distinct_partitions_into` (`rm_sequences_distinct_partitions_into`)

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Call:**

```c
int32_t rm_sequences_distinct_partitions_into(uint64_t * out, size_t out_len, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `uint64_t *` | elements | The array that receives the terms. The caller owns it. | Not `NULL`, even for length 0. |
| `out_len` | `size_t` | elements | Number of elements of `out`. | 0 to 792 |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `out[n]` holds q(n), the number of partitions of n into different parts. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out[10];
int32_t rc = rm_sequences_distinct_partitions_into(out, 10, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
for (size_t i = 0; i < 10; i++) printf("%s%" PRIu64, i ? " " : "", out[i]);
printf("\n");
```

```text
1 1 1 2 2 3 4 5 6 8
```

**Method:** It adds each part size in turn, in reverse order, with exact sums.

### `is_prime` (`rm_sequences_is_prime`)

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Call:**

```c
int32_t rm_sequences_is_prime(uint64_t n, int32_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | any a 64-bit unsigned number value. Numbers below 2 are not prime. | none beyond the type. |
| `out` | `int32_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `true` or `false`. The answer is exact for every a 64-bit unsigned number. The function writes it through: `out` (`int32_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| none | This function gives no library error for a valid call. | Nothing. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
int32_t out;
int32_t rc = rm_sequences_is_prime(1000000007, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%d" "\n", out);
```

```text
1
```

**Method:** It uses a fixed test that is correct for every a 64-bit unsigned number.

### `next_prime` (`rm_sequences_next_prime`)

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Call:**

```c
int32_t rm_sequences_next_prime(uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | Any a 64-bit unsigned number value. the answer is above n | also when n is prime. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The smallest prime above n. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_OVERFLOW` | No larger prime fits `u64`. The largest `u64` prime is 18446744073709551557 | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_next_prime(100, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
101
```

**Method:** It tests n+1, n+2 and so on until it finds a prime.

### `prev_prime` (`rm_sequences_prev_prime`)

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Call:**

```c
int32_t rm_sequences_prev_prime(uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | a a 64-bit unsigned number value of at least 3. | none beyond the type. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The largest prime below n. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_NO_VALUE` | `n` is 2 or less, because no prime exists below 2. | Give an input that has an answer. See the limits in Inputs. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_prev_prime(100, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
97
```

**Method:** It tests n-1, n-2 and so on down until it finds a prime.

### `primes_into` (`rm_sequences_primes_into`)

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Call:**

```c
int32_t rm_sequences_primes_into(uint64_t * out, size_t out_len, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `uint64_t *` | elements | The array that receives the terms. The caller owns it. | Not `NULL`, even for length 0. |
| `out_len` | `size_t` | elements | Number of elements of `out`. | 0 or more |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `out[i]` holds the (i+1)-th prime, so `out[0]` is 2. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| none | This function gives no library error for a valid call. | Nothing. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out[10];
int32_t rc = rm_sequences_primes_into(out, 10, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
for (size_t i = 0; i < 10; i++) printf("%s%" PRIu64, i ? " " : "", out[i]);
printf("\n");
```

```text
2 3 5 7 11 13 17 19 23 29
```

**Method:** It walks the primes in order with a prime test.

### `nth_prime` (`rm_sequences_nth_prime`)

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Call:**

```c
int32_t rm_sequences_nth_prime(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | The place | 1 to 4294967295. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The n-th prime. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_nth_prime(1000, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
7919
```

**Method:** It walks the primes in order and counts them.

### `totient` (`rm_sequences_totient`)

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Call:**

```c
int32_t rm_sequences_totient(uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | The input number. | 1 to 18446744073709551615. totient(1) is 1. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. Euler's totient of n. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_totient(36, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
12
```

**Method:** It splits n into prime factors and applies the product formula.

### `mobius` (`rm_sequences_mobius`)

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Call:**

```c
int32_t rm_sequences_mobius(uint64_t n, int8_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | The input number. | 1 to 18446744073709551615. |
| `out` | `int8_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The Moebius value: -1, 0 or 1. The function writes it through: `out` (`int8_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
int8_t out;
int32_t rc = rm_sequences_mobius(30, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%d" "\n", (int)out);
```

```text
-1
```

**Method:** It splits n into prime factors and looks at their powers.

### `divisor_count` (`rm_sequences_divisor_count`)

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Call:**

```c
int32_t rm_sequences_divisor_count(uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | The input number. | 1 to 18446744073709551615. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The number of divisors of n. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_divisor_count(36, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
9
```

**Method:** It splits n into prime factors and multiplies the powers plus 1.

### `divisor_sigma` (`rm_sequences_divisor_sigma`)

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Call:**

```c
int32_t rm_sequences_divisor_sigma(uint32_t k, uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `uint32_t` | none | The power | 0 to 4294967295. |
| `n` | `uint64_t` | none | The input number. | 1 to 18446744073709551615. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The sum of d to the power k, over all divisors d of n. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 64 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t out;
int32_t rc = rm_sequences_divisor_sigma(1, 12, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
28
```

**Method:** It splits n into prime factors and multiplies the sum for each prime.

### `omega` (`rm_sequences_omega`)

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Call:**

```c
int32_t rm_sequences_omega(uint64_t n, uint32_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | The input number. | 1 to 18446744073709551615. |
| `out` | `uint32_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The number of different prime factors. The function writes it through: `out` (`uint32_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint32_t out;
int32_t rc = rm_sequences_omega(360, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu32 "\n", out);
```

```text
3
```

**Method:** It splits n into prime factors and counts them once each.

### `big_omega` (`rm_sequences_big_omega`)

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Call:**

```c
int32_t rm_sequences_big_omega(uint64_t n, uint32_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | The input number. | 1 to 18446744073709551615. |
| `out` | `uint32_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The number of prime factors with repeats. The function writes it through: `out` (`uint32_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint32_t out;
int32_t rc = rm_sequences_big_omega(360, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu32 "\n", out);
```

```text
6
```

**Method:** It splits n into prime factors and adds the powers.

### `binomial_transform` (`rm_sequences_binomial_transform`)

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Call:**

```c
int32_t rm_sequences_binomial_transform(const rm_sequences_i128 * a, size_t a_len, rm_sequences_i128 * out, size_t out_len, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_sequences_i128 *` | elements | The input terms The caller owns it. | at most 128 whole numbers (a 128-bit signed number). Not `NULL`. |
| `a_len` | `size_t` | elements | Number of elements of `a`. | Must match the real length of the array. |
| `out` | `rm_sequences_i128 *` | elements | an array that is at least as long as `a`. The caller owns it. | none beyond the type. Not `NULL`. |
| `out_len` | `size_t` | elements | Number of elements of `out`. | Must match the real length of the array. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `out` holds the transformed terms. The function writes it through: `out` (`rm_sequences_i128 *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `a` has more than 128 terms, `out` is shorter than `a`. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 128 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
rm_sequences_i128 a[] = {1, 2, 3, 4, 5, 6};
rm_sequences_i128 out[6];
int32_t rc = rm_sequences_binomial_transform(a, 6, out, 6, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
for (size_t i = 0; i < 6; i++) printf("%s%lld", i ? " " : "", (long long)out[i]);
printf("\n");
```

```text
1 3 8 20 48 112
```

**Method:** It sums each term with its binomial weight, with checked arithmetic.

### `inverse_binomial_transform` (`rm_sequences_inverse_binomial_transform`)

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Call:**

```c
int32_t rm_sequences_inverse_binomial_transform(const rm_sequences_i128 * a, size_t a_len, rm_sequences_i128 * out, size_t out_len, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_sequences_i128 *` | elements | The input terms The caller owns it. | at most 128 whole numbers (a 128-bit signed number). Not `NULL`. |
| `a_len` | `size_t` | elements | Number of elements of `a`. | Must match the real length of the array. |
| `out` | `rm_sequences_i128 *` | elements | an array that is at least as long as `a`. The caller owns it. | none beyond the type. Not `NULL`. |
| `out_len` | `size_t` | elements | Number of elements of `out`. | Must match the real length of the array. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `out` holds the original terms. The function writes it through: `out` (`rm_sequences_i128 *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `a` has more than 128 terms, `out` is shorter than `a`. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 128 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
rm_sequences_i128 a[] = {1, 2, 3, 4, 5, 6};
rm_sequences_i128 out[6];
int32_t rc = rm_sequences_inverse_binomial_transform(a, 6, out, 6, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
for (size_t i = 0; i < 6; i++) printf("%s%lld", i ? " " : "", (long long)out[i]);
printf("\n");
```

```text
1 1 0 0 0 0
```

**Method:** It sums each term with its binomial weight and an alternating sign.

### `mobius_transform` (`rm_sequences_mobius_transform`)

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Call:**

```c
int32_t rm_sequences_mobius_transform(const rm_sequences_i128 * a, size_t a_len, rm_sequences_i128 * out, size_t out_len, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_sequences_i128 *` | elements | The input terms The caller owns it. | indexed from 1 (`a[0]` is the first term). Not `NULL`. |
| `a_len` | `size_t` | elements | Number of elements of `a`. | Must match the real length of the array. |
| `out` | `rm_sequences_i128 *` | elements | an array that is at least as long as `a`. The caller owns it. | none beyond the type. Not `NULL`. |
| `out_len` | `size_t` | elements | Number of elements of `out`. | Must match the real length of the array. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `out` holds the transformed terms. The function writes it through: `out` (`rm_sequences_i128 *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `out` is shorter than `a`. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 128 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
rm_sequences_i128 a[] = {1, 2, 3, 4, 5, 6};
rm_sequences_i128 out[6];
int32_t rc = rm_sequences_mobius_transform(a, 6, out, 6, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
for (size_t i = 0; i < 6; i++) printf("%s%lld", i ? " " : "", (long long)out[i]);
printf("\n");
```

```text
1 1 2 2 4 2
```

**Method:** It sums each term with the Moebius value of the quotient.

### `inverse_mobius_transform` (`rm_sequences_inverse_mobius_transform`)

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Call:**

```c
int32_t rm_sequences_inverse_mobius_transform(const rm_sequences_i128 * a, size_t a_len, rm_sequences_i128 * out, size_t out_len, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_sequences_i128 *` | elements | The input terms The caller owns it. | indexed from 1. Not `NULL`. |
| `a_len` | `size_t` | elements | Number of elements of `a`. | Must match the real length of the array. |
| `out` | `rm_sequences_i128 *` | elements | an array that is at least as long as `a`. The caller owns it. | none beyond the type. Not `NULL`. |
| `out_len` | `size_t` | elements | Number of elements of `out`. | Must match the real length of the array. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `out` holds the summed terms. The function writes it through: `out` (`rm_sequences_i128 *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `out` is shorter than `a`. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 128 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
rm_sequences_i128 a[] = {1, 2, 3, 4, 5, 6};
rm_sequences_i128 out[6];
int32_t rc = rm_sequences_inverse_mobius_transform(a, 6, out, 6, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
for (size_t i = 0; i < 6; i++) printf("%s%lld", i ? " " : "", (long long)out[i]);
printf("\n");
```

```text
1 3 4 7 6 12
```

**Method:** It adds the terms at every divisor of each place.

### `euler_transform` (`rm_sequences_euler_transform`)

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Call:**

```c
int32_t rm_sequences_euler_transform(const rm_sequences_i128 * a, size_t a_len, rm_sequences_i128 * out, size_t out_len, rm_sequences_i128 * work, size_t work_len, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_sequences_i128 *` | elements | The input terms The caller owns it. | indexed from 1 (`a[0]` is the first term). Not `NULL`. |
| `a_len` | `size_t` | elements | Number of elements of `a`. | Must match the real length of the array. |
| `out` | `rm_sequences_i128 *` | elements | an array at least as long as `a`. The caller owns it. | none beyond the type. Not `NULL`. |
| `out_len` | `size_t` | elements | Number of elements of `out`. | Must match the real length of the array. |
| `work` | `rm_sequences_i128 *` | elements | an array at least as long as `a`. The caller owns it. | none beyond the type. Not `NULL`. |
| `work_len` | `size_t` | elements | Number of elements of `work`. | Must match the real length of the array. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `out[0]` holds the first output term (index 1). The function writes it through: `out` (`rm_sequences_i128 *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `out` or `work` is shorter than `a`. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 128 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
rm_sequences_i128 a[] = {1, 2, 3, 4, 5, 6};
rm_sequences_i128 out[6];
rm_sequences_i128 work[6];
int32_t rc = rm_sequences_euler_transform(a, 6, out, 6, work, 6, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
for (size_t i = 0; i < 6; i++) printf("%s%lld", i ? " " : "", (long long)out[i]);
printf("\n");
```

```text
1 3 6 13 24 48
```

**Method:** It builds the output with a sum over divisors and an exact division.

### `inverse_euler_transform` (`rm_sequences_inverse_euler_transform`)

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Call:**

```c
int32_t rm_sequences_inverse_euler_transform(const rm_sequences_i128 * b, size_t b_len, rm_sequences_i128 * out, size_t out_len, rm_sequences_i128 * work, size_t work_len, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `const rm_sequences_i128 *` | elements | The input terms The caller owns it. | indexed from 1. Not `NULL`. |
| `b_len` | `size_t` | elements | Number of elements of `b`. | Must match the real length of the array. |
| `out` | `rm_sequences_i128 *` | elements | an array at least as long as `b`. The caller owns it. | none beyond the type. Not `NULL`. |
| `out_len` | `size_t` | elements | Number of elements of `out`. | Must match the real length of the array. |
| `work` | `rm_sequences_i128 *` | elements | an array at least as long as `b`. The caller owns it. | none beyond the type. Not `NULL`. |
| `work_len` | `size_t` | elements | Number of elements of `work`. | Must match the real length of the array. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `out[0]` holds the first recovered term (index 1). The function writes it through: `out` (`rm_sequences_i128 *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `out` or `work` is shorter than `b`. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 128 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
rm_sequences_i128 a[] = {1, 2, 3, 4, 5, 6};
rm_sequences_i128 out[6];
rm_sequences_i128 work[6];
int32_t rc = rm_sequences_inverse_euler_transform(a, 6, out, 6, work, 6, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
for (size_t i = 0; i < 6; i++) printf("%s%lld", i ? " " : "", (long long)out[i]);
printf("\n");
```

```text
1 1 1 0 0 -1
```

**Method:** It solves for each term in turn with exact arithmetic.

### `berlekamp_massey` (`rm_sequences_berlekamp_massey`)

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Call:**

```c
int32_t rm_sequences_berlekamp_massey(const uint64_t * seq, size_t seq_len, uint64_t p, uint64_t * out, size_t out_len, uint64_t * work, size_t work_len, size_t * written, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `const uint64_t *` | elements | The terms The caller owns it. | each from 0 up to below `p`. Not `NULL`. |
| `seq_len` | `size_t` | elements | Number of elements of `seq`. | Must match the real length of the array. |
| `p` | `uint64_t` | none | a prime from 2 to 18446744073709551615. | none beyond the type. |
| `out` | `uint64_t *` | elements | an array with at least as many places as `seq`. The caller owns it. | none beyond the type. Not `NULL`. |
| `out_len` | `size_t` | elements | Number of elements of `out`. | Must match the real length of the array. |
| `work` | `uint64_t *` | elements | An array of at least 2 times the length of `seq` The caller owns it. | plus 2. Not `NULL`. |
| `work_len` | `size_t` | elements | Number of elements of `work`. | Must match the real length of the array. |
| `written` | `size_t *` | elements | The function writes the count of valid output elements here. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The length L of the rule. The first L places of `out` hold its coefficients. The function writes it through: `out` (`uint64_t *`), `written` (`size_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `p` is not prime, a term is `p` or more. A buffer is too short. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t seq[] = {1, 1, 2, 3, 5, 8, 13, 21};
uint64_t out[8];
uint64_t work[18];
size_t written;
int32_t rc = rm_sequences_berlekamp_massey(seq, 8, 101, out, 8, work, 18, &written, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
for (size_t i = 0; i < written; i++) printf("%s%" PRIu64, i ? " " : "", out[i]);
printf("\n");
```

```text
1 1
```

**Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

### `guess_linear_recurrence` (`rm_sequences_guess_linear_recurrence`)

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Call:**

```c
int32_t rm_sequences_guess_linear_recurrence(const rm_sequences_i128 * seq, size_t seq_len, rm_sequences_i128 * out, size_t out_len, uint64_t * work, size_t work_len, size_t * written, int32_t * found, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `const rm_sequences_i128 *` | elements | the terms (a 128-bit signed number). The caller owns it. | none beyond the type. Not `NULL`. |
| `seq_len` | `size_t` | elements | Number of elements of `seq`. | Must match the real length of the array. |
| `out` | `rm_sequences_i128 *` | elements | an array with at least as many places as `seq`. The caller owns it. | none beyond the type. Not `NULL`. |
| `out_len` | `size_t` | elements | Number of elements of `out`. | Must match the real length of the array. |
| `work` | `uint64_t *` | elements | An array of at least 5 times the length of `seq` The caller owns it. | plus 2. Not `NULL`. |
| `work_len` | `size_t` | elements | Number of elements of `work`. | Must match the real length of the array. |
| `written` | `size_t *` | elements | The function writes the count of valid output elements here. | Not `NULL`. |
| `found` | `int32_t *` | none | The function writes 1 when the answer exists and 0 when it does not. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. `Some(L)` when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of `out` hold the coefficients. It gives `None` when no such rule exists. The function writes it through: `out` (`rm_sequences_i128 *`), `written` (`size_t *`), `found` (`int32_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `out` or `work` is too short. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 128 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
rm_sequences_i128 seq[] = {0, 1, 1, 2, 3, 5, 8, 13, 21, 34};
rm_sequences_i128 out[10];
uint64_t work[52];
size_t written;
int32_t found;
int32_t rc = rm_sequences_guess_linear_recurrence(seq, 10, out, 10, work, 52, &written, &found, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
if (!found) { printf("none\n"); return 0; }
for (size_t i = 0; i < written; i++) printf("%s%lld", i ? " " : "", (long long)out[i]);
printf("\n");
```

```text
1 1
```

**Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

### `linear_recurrence_nth` (`rm_sequences_linear_recurrence_nth`)

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Call:**

```c
int32_t rm_sequences_linear_recurrence_nth(const rm_sequences_i128 * coeffs, size_t coeffs_len, const rm_sequences_i128 * init, size_t init_len, uint64_t n, rm_sequences_i128 * work, size_t work_len, rm_sequences_i128 * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `const rm_sequences_i128 *` | elements | The coefficients The caller owns it. | at least 1, with the one for the previous term first. Not `NULL`. |
| `coeffs_len` | `size_t` | elements | Number of elements of `coeffs`. | Must match the real length of the array. |
| `init` | `const rm_sequences_i128 *` | elements | The first terms The caller owns it. | as many as `coeffs`. Not `NULL`. |
| `init_len` | `size_t` | elements | Number of elements of `init`. | Must match the real length of the array. |
| `n` | `uint64_t` | none | The index | from 0. |
| `work` | `rm_sequences_i128 *` | elements | An array at least as long as `coeffs`. it takes n steps The caller owns it. | so a very large n is slow. Not `NULL`. |
| `work_len` | `size_t` | elements | Number of elements of `work`. | Must match the real length of the array. |
| `out` | `rm_sequences_i128 *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The exact term a(n) as an a 128-bit signed number. The function writes it through: `out` (`rm_sequences_i128 *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `coeffs` is empty, `init` has another length, `work` is too short. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_OVERFLOW` | The exact result does not fit 128 bits. | Use a smaller input. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
rm_sequences_i128 coeffs[] = {1, 1};
rm_sequences_i128 init[] = {0, 1};
rm_sequences_i128 work[2];
rm_sequences_i128 out;
int32_t rc = rm_sequences_linear_recurrence_nth(coeffs, 2, init, 2, 50, work, 2, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%lld\n", (long long)out);
```

```text
12586269025
```

**Method:** It runs the rule n times with checked arithmetic.

### `linear_recurrence_nth_mod` (`rm_sequences_linear_recurrence_nth_mod`)

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Call:**

```c
int32_t rm_sequences_linear_recurrence_nth_mod(const uint64_t * coeffs, size_t coeffs_len, const uint64_t * init, size_t init_len, uint64_t n, uint64_t p, uint64_t * work, size_t work_len, uint64_t * out, RmSequencesErrorDetail * detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `const uint64_t *` | elements | The coefficients The caller owns it. | each below `p`. Not `NULL`. |
| `coeffs_len` | `size_t` | elements | Number of elements of `coeffs`. | Must match the real length of the array. |
| `init` | `const uint64_t *` | elements | The first terms The caller owns it. | each below `p`, as many as `coeffs`. Not `NULL`. |
| `init_len` | `size_t` | elements | Number of elements of `init`. | Must match the real length of the array. |
| `n` | `uint64_t` | none | The index | from 0. |
| `p` | `uint64_t` | none | The modulus | 2 or more. |
| `work` | `uint64_t *` | elements | an array of at least 4 times the length of `coeffs`. The caller owns it. | none beyond the type. Not `NULL`. |
| `work_len` | `size_t` | elements | Number of elements of `work`. | Must match the real length of the array. |
| `out` | `uint64_t *` | none | The function writes the result here. The caller owns this memory. | Not `NULL`. |
| `detail` | `RmSequencesErrorDetail *` | none | Optional place for the error detail. The caller owns it. | May be `NULL`. |

**Result:** The call returns an `int32_t` status. The term a(n) modulo `p`. The function writes it through: `out` (`uint64_t *`). Unit: none.

**Errors:**

| Kind | Cause | What to correct |
|---|---|---|
| `RM_SEQUENCES_INVALID_INPUT` | `p` is less than 2, `coeffs` is empty or has a value of `p` or more, `init` has another length or a value of `p` or more. `work` is too short. | Give a value inside the limits of the Inputs table. |
| `RM_SEQUENCES_NULL_POINTER` | A required pointer is `NULL`. | Pass a valid pointer. Only `detail` may be `NULL`. |

**Example:**

```c
uint64_t coeffs[] = {1, 1};
uint64_t init[] = {0, 1};
uint64_t work[8];
uint64_t out;
int32_t rc = rm_sequences_linear_recurrence_nth_mod(coeffs, 2, init, 2, 1000, 1000000007, work, 8, &out, NULL);
if (rc != RM_SEQUENCES_OK) return 1;
printf("%" PRIu64 "\n", out);
```

```text
517691607
```

**Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

For transforms, `out_len` must be at least the input length N; the binomial pair
accepts at most 128 terms. Euler work needs at least N entries. Berlekamp-Massey
needs prime `p`, residues below `p`, `out_len >= N` and `work_len >= 2*N + 2`.
Guessing needs `out_len >= N` and `work_len >= 5*N + 2`. Recurrence evaluation
needs nonempty coefficients of length L and exactly L initial terms; work needs
L entries for exact evaluation or 4*L for modular evaluation. Modular evaluation
requires `p >= 2` and residues below `p`. Output tails beyond the returned count
or the input length are not additional results.

## Errors

Success is `RM_SEQUENCES_OK` (0). An error code is
`kind + 256 * (position + 1)` when an argument is identified; otherwise it is
just `kind`. Here `position` is the zero-based position in the C parameter list,
including pointer/length pairs and output parameters. Decode it as
`code / 256 - 1`; -1 means no argument position. Extract the kind with
`rm_sequences_error_kind(code)` (the low 8 bits), not by comparing the full code
to a kind constant. `rm_sequences_error_kind_name(code)` accepts the full code.

| Constant (`RM_SEQUENCES_` prefix) | Kind | Name | Meaning |
|---|---|---|---|
| `OK` | 0 | `ok` | Success |
| `INVALID_INPUT` | 1 | `invalid_input` | Core domain or buffer-length error |
| `OVERFLOW` | 2 | `overflow` | Exact result or required intermediate does not fit |
| `NO_VALUE` | 3 | `no_value` | Core cannot supply a value, such as a prime below 2 |
| `NULL_POINTER` | 4 | `null_pointer` | A required pointer is null |
| `PANIC` | 5 | `panic` | Internal panic caught in the default `std` build |
| `UNKNOWN_ERROR` | 6 | `unknown_error` | An unknown core error variant |

Unrecognized kind numbers have the name `unknown`. Returned names and the
version string have static lifetime; do not free or modify them. Panic catching
requires unwinding; an aborting panic cannot become an error code.

`RmSequencesErrorDetail` has the following fields in header order:

| Field | C type | Meaning |
|---|---|---|
| `code` | `int32_t` | Full encoded return code |
| `set` | `uint32_t` | Bit mask identifying populated numeric fields |
| `expected`, `found`, `index` | `uint64_t` | Numeric context when its mask bit is set |
| `expected_value`, `found_value` | `double` | Floating context when its mask bit is set |
| `field` | `char[32]` | Core argument name, or C argument name for a null pointer |
| `reason` | `char[128]` | Explanation |

The mask bits are `RM_SEQUENCES_DETAIL_EXPECTED` (1), `FOUND` (2), `INDEX` (4),
`EXPECTED_VALUE` (8), and `FOUND_VALUE` (16), each with the same
`RM_SEQUENCES_DETAIL_` prefix. Current core error variants supply text only,
so `set` and the numeric fields are zero. `field` and `reason` contain
zero-terminated UTF-8; text is truncated at a character boundary if necessary.
On success the entire detail's fields are zeroed. On error detail is written
once after the call; it is not a global last-error buffer.

The helper functions:

- `int32_t rm_sequences_error_kind(int32_t code);` gives the kind of a full code.
- `const char * rm_sequences_error_kind_name(int32_t code);` gives a static name for a code.
- `const char * rm_sequences_version(void);` gives the static version text of the core library.

## Number types

A Rust function `name` becomes `rm_sequences_name`. The C ABI uses fixed-width
integers: `u64` is `uint64_t`, `u32` is `uint32_t`, `i8` is `int8_t`, `usize` is
`size_t`, and `i128`/`u128` use the native types above. Booleans are `int32_t`
zero or one. There is no floating-point sequence API; the example converts small
results to `double` only to print them with `%.15g`. For large exact integers,
print the integer type directly, without conversion to `double`.

Each sequence function returns an `int32_t` status. A scalar result is written
through `out`; a slice is a pointer and an element count, not a byte count.
The final argument is always `RmSequencesErrorDetail *detail`, which may be
`NULL`. Helpers have no detail argument. An optional result uses `found`:
on success, 1 means present; 0 means absent and the value or written count is 0.
Absence in a membership or guess call is a successful result, not `NO_VALUE`.

The caller owns output and scratch buffers. Non-null pointers must be aligned,
valid for their types and lengths, and writable where required. Even a zero-length
slice needs a valid non-null pointer; slice byte sizes must fit `isize::MAX`.
Mutable buffers, scalar outputs and detail must not overlap one another or input
slices. Null checks cannot detect dangling pointers or incorrect lengths.

Scalar outputs and option flags are written only on success. Slice operations
may modify buffers before an error; after an error, do not use their contents as
results. Scratch storage is temporary. Input rules and checked-overflow rules
are those of the corresponding Rust function in [the function index](../README.md#function-index)
and its module documentation/specification. An integer that does not fit the
selected output type, or a checked intermediate required by the method, yields
`OVERFLOW`; it is never wrapped or saturated.

### Memory and threads

The library stores no error state. Independent calls may run on different threads
with separate output, work and detail storage. Do not access a call's mutable
storage concurrently. Read-only input may be shared when it cannot overlap any
mutable storage used by a call. Each thread reads its own detail directly;
no last-error lookup or thread-local error state is needed.

## Accuracy

Every successful result is exact. The library never rounds, and it never wraps or saturates. The results of all 38 functions were compared with exact integer values that a separate program computed from the definitions, through the C functions of the library. The comparison uses integer equality, not an error tolerance. The largest error is 0. The comparison is not a speed test, and it is not a proof for all inputs.

## Release notes

- Unreleased: the C library has a documented ABI for all 38 sequence functions and 3 helpers, with a checked static and shared example. This page has a plain-language section for each function.
- The library has no release yet. Build it from a checkout, as the Install section shows.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Help

To report a problem or ask a question, open an issue: https://github.com/ricemath/ricemath-sequences/issues

## Technical notes

- The header `capi/include/ricemath_sequences.h` is generated from `capi/src/lib.rs`. Do not edit it by hand:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

- The gate checks the header against the source and compares its function names with the symbols that the shared library exports.
- The gate builds the example `capi/examples/example.c` as a static and as a shared program and compares both outputs with the block above that has the marker `expected output of capi/examples/example.c`.
- The test `capi/tests/page_examples.rs` compiles and runs each C program and each function example of this page and compares the output with the text block after it.
- Input rules and checked-overflow rules are those of the core Rust crate. Its function index is at https://github.com/ricemath/ricemath-sequences/blob/main/README.md

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
