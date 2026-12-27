# ricemath-sequences, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type that you chose, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

Students, teachers, programmers and puzzle fans use it. Anyone who needs exact counting numbers can use it.


## Install

The C library is in this repository. Build it from a checkout.
It is not in a package registry.
Use a Rust toolchain that supports edition 2024 and a C99 compiler.
Eighteen functions need a compiler with 128-bit integers: see [Compilers and 128-bit integers](#compilers-and-128-bit-integers).
The commands below support Linux with GCC or Clang.
The header also works with C++11 through `extern "C"`.

From the checkout root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-sequences-capi
```

The following Linux commands use a C99 compiler with native `__int128` support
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
installation. These commands describe the Linux layout.

Include the header with `#include "ricemath_sequences.h"`.

The shared library names itself (`libricemath_sequences_capi.so` on Linux, `@rpath/libricemath_sequences_capi.dylib` on macOS), so a program finds it in the folder where it is installed, through the standard library folders or an rpath set at link time; it does not look in the build folder.

## Quick start

Save this program as `example.c`.
In a link command above, replace `capi/examples/example.c` with `example.c`.

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_binomial(12, 5, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
792
```

This program reads the error kind and the caller-owned detail record:

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    uint64_t value = 0;
    RmSequencesErrorDetail detail = {0};
    int32_t code = rm_sequences_totient(0, &value, &detail);
    if (rm_sequences_error_kind(code) != RM_SEQUENCES_INVALID_INPUT) return EXIT_FAILURE;
    printf("%s: %s: %s\n", rm_sequences_error_kind_name(code), detail.field, detail.reason);
    return EXIT_SUCCESS;
}
```

```text
invalid_input: n: must be positive
```

## Compilers and 128-bit integers

Eighteen functions take or return a 128-bit integer (`rm_sequences_u128` or `rm_sequences_i128`).
The header declares them only when the compiler defines `__SIZEOF_INT128__`. GCC, Clang and clang-cl define it.
On other compilers, such as the Microsoft compiler `cl`, the header defines `RM_SEQUENCES_NO_INT128` as 1 and leaves these functions out. All other functions are declared for every compiler.

The functions that need a 128-bit integer are:

- `euler_transform` and `inverse_euler_transform`
- `binomial_transform`, `inverse_binomial_transform`, `mobius_transform` and `inverse_mobius_transform`
- `linear_recurrence_nth` and `guess_linear_recurrence`
- `fibonacci_index`
- `motzkin_u128`, `schroeder_large_u128`, `schroeder_small_u128`, `zigzag` and `zigzag_u128`
- `bernoulli` and `genocchi`
- `is_prime_u128` and `factor_u128`

On a compiler without 128-bit integers, use the 64-bit functions instead, or build with GCC, Clang or clang-cl.

## Functions

A C ABI is the set of types and calls used to link a C program with the library.
A pointer identifies a memory location. NULL is the null pointer.
A status code reports success or an error.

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


Section headings use short names. Each C symbol starts with `rm_sequences_`.
All sequence calls return a status. Read the result only on success.
All pointers except `detail` are required, even when a length is zero.
The caller owns all input, result, work and detail memory.

[`rm_sequences_totient`](#totient) | [`rm_sequences_mobius`](#mobius) | [`rm_sequences_divisor_count`](#divisor_count) | [`rm_sequences_divisor_sigma`](#divisor_sigma) | [`rm_sequences_omega`](#omega) | [`rm_sequences_big_omega`](#big_omega) | [`rm_sequences_binomial`](#binomial) | [`rm_sequences_catalan`](#catalan) | [`rm_sequences_bell`](#bell) | [`rm_sequences_stirling2`](#stirling2) | [`rm_sequences_stirling1`](#stirling1) | [`rm_sequences_berlekamp_massey`](#berlekamp_massey) | [`rm_sequences_factorial`](#factorial) | [`rm_sequences_double_factorial`](#double_factorial) | [`rm_sequences_subfactorial`](#subfactorial) | [`rm_sequences_polygonal`](#polygonal) | [`rm_sequences_pyramidal`](#pyramidal) | [`rm_sequences_polygonal_index`](#polygonal_index) | [`rm_sequences_euler_transform`](#euler_transform) | [`rm_sequences_inverse_euler_transform`](#inverse_euler_transform) | [`rm_sequences_fibonacci`](#fibonacci) | [`rm_sequences_lucas`](#lucas) | [`rm_sequences_fibonacci_into`](#fibonacci_into) | [`rm_sequences_fibonacci_index`](#fibonacci_index) | [`rm_sequences_guess_linear_recurrence`](#guess_linear_recurrence) | [`rm_sequences_linear_recurrence_nth`](#linear_recurrence_nth) | [`rm_sequences_linear_recurrence_nth_mod`](#linear_recurrence_nth_mod) | [`rm_sequences_partitions_into`](#partitions_into) | [`rm_sequences_distinct_partitions_into`](#distinct_partitions_into) | [`rm_sequences_primes_into`](#primes_into) | [`rm_sequences_is_prime`](#is_prime) | [`rm_sequences_next_prime`](#next_prime) | [`rm_sequences_prev_prime`](#prev_prime) | [`rm_sequences_nth_prime`](#nth_prime) | [`rm_sequences_motzkin`](#motzkin) | [`rm_sequences_motzkin_u128`](#motzkin_u128) | [`rm_sequences_schroeder_large`](#schroeder_large) | [`rm_sequences_schroeder_large_u128`](#schroeder_large_u128) | [`rm_sequences_schroeder_small`](#schroeder_small) | [`rm_sequences_schroeder_small_u128`](#schroeder_small_u128) | [`rm_sequences_zigzag`](#zigzag) | [`rm_sequences_zigzag_u128`](#zigzag_u128) | [`rm_sequences_zigzag_work_len`](#zigzag_work_len) | [`rm_sequences_bernoulli`](#bernoulli) | [`rm_sequences_genocchi`](#genocchi) | [`rm_sequences_prime_count_work_len`](#prime_count_work_len) | [`rm_sequences_prime_count`](#prime_count) | [`rm_sequences_binomial_transform`](#binomial_transform) | [`rm_sequences_inverse_binomial_transform`](#inverse_binomial_transform) | [`rm_sequences_mobius_transform`](#mobius_transform) | [`rm_sequences_inverse_mobius_transform`](#inverse_mobius_transform) | [`rm_sequences_is_prime_u128`](#is_prime_u128) | [`rm_sequences_factor`](#factor) | [`rm_sequences_factor_u128`](#factor_u128) | [`rm_sequences_radical`](#radical) | [`rm_sequences_abc_quality`](#abc_quality) | [`rm_sequences_error_kind`](#error_kind) | [`rm_sequences_error_kind_name`](#error_kind_name) | [`rm_sequences_version`](#version)

### `fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Call:** `int32_t rm_sequences_fibonacci(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based term index | 0 to 93; larger results overflow |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The Fibonacci number F(n).

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_fibonacci(10, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
55
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Call:** `int32_t rm_sequences_lucas(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

The first terms are L(0) = 2 and L(1) = 1.

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The Lucas number L(n).

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_lucas(10, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
123
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `fibonacci_into`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Call:** `int32_t rm_sequences_fibonacci_into(uint64_t * out, size_t out_len, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Number of out elements | 0 to 94 terms |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. `out[i]` holds F(i) for each place i.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out[8] = {0};
    int32_t code = rm_sequences_fibonacci_into(out, 8, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    for (size_t i = 0; i < 8; ++i) {
        printf("%s%jd", i == 0 ? "" : ", ", (intmax_t)out[i]);
    }
    putchar('\n');
    return EXIT_SUCCESS;
}
```

```text
0, 1, 1, 2, 3, 5, 8, 13
```

**Method:** It adds the two previous terms along the buffer.

### `fibonacci_index`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Call:** `int32_t rm_sequences_fibonacci_index(rm_sequences_u128 x, uint32_t * out, int32_t * found, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `rm_sequences_u128` | dimensionless integer | Number to test | 0 to 2^128 - 1 |
| `out` | `uint32_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `found` | `int32_t *` | record or flag | Presence flag | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint32_t *`; unit: dimensionless integers. `found = 1` when x is the Fibonacci number F(n), and `found = 0` otherwise. `out` receives the index when `found` is 1. Both are 0 when absent.

When a value appears twice, the result is the first index.

**Errors:**

- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint32_t out = 0;
    int32_t found = 0;
    int32_t code = rm_sequences_fibonacci_index(55, &out, &found, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    if (found) printf("%jd\n", (intmax_t)out);
    else puts("absent");
    return EXIT_SUCCESS;
}
```

```text
10
```

**Method:** It walks up the Fibonacci numbers until it reaches or passes x.

### `binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Call:** `int32_t rm_sequences_binomial(uint64_t n, uint64_t k, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | dimensionless integer | Number of things | 0 to 2^64 - 1 |
| `k` | `uint64_t` | dimensionless integer | Number to select | 0 to 2^64 - 1; k > n gives 0 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The binomial coefficient C(n, k).

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_binomial(12, 5, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
792
```

**Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

### `catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Call:** `int32_t rm_sequences_catalan(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1; values above 1000 always overflow |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The Catalan number C(n).

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_catalan(5, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
42
```

**Method:** It builds each term from the term before it with an exact division.

### `bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Call:** `int32_t rm_sequences_bell(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Number of things | 0 to 2^32 - 1; values of 64 or more always overflow |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The Bell number B(n).

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_bell(5, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
52
```

**Method:** It builds a triangle of sums, row by row, and reads the last entry.

### `stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Call:** `int32_t rm_sequences_stirling2(uint32_t n, uint32_t k, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Number of things | 0 to 65535 |
| `k` | `uint32_t` | dimensionless integer | Number of groups | 0 to 2^32 - 1; k > n gives 0 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The Stirling number of the second kind S(n, k).

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: n exceeds 65535. Use n <= 65535.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_stirling2(5, 3, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
25
```

**Method:** It updates a narrow band of values with an exact sum for each group.

### `stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Call:** `int32_t rm_sequences_stirling1(uint32_t n, uint32_t k, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Number of things | 0 to 65535 |
| `k` | `uint32_t` | dimensionless integer | Number of cycles | 0 to 2^32 - 1; k > n gives 0 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The unsigned Stirling number of the first kind c(n, k).

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: n exceeds 65535. Use n <= 65535.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_stirling1(5, 3, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
35
```

**Method:** It updates a narrow band of values with an exact sum for each cycle.

### `factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Call:** `int32_t rm_sequences_factorial(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Number of things | 0 to 20; larger results overflow |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

For n = 0, the result is 1.

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. n!

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_factorial(6, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
720
```

**Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

### `double_factorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Call:** `int32_t rm_sequences_double_factorial(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Number of things | 0 to 2^32 - 1 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

For n = 0, the result is 1.

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. n!!

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_double_factorial(7, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
105
```

**Method:** It multiplies every second number with checked arithmetic.

### `subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Call:** `int32_t rm_sequences_subfactorial(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Number of things | 0 to 2^32 - 1 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The subfactorial !n.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_subfactorial(5, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
44
```

**Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

### `polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Call:** `int32_t rm_sequences_polygonal(uint32_t s, uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint32_t` | dimensionless integer | Number of polygon sides | 3 to 2^32 - 1 |
| `n` | `uint64_t` | dimensionless integer | Zero-based term index | 0 to 2^64 - 1 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The n-th s-gonal number.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: s is less than 3. Use at least 3 sides.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_polygonal(4, 5, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
25
```

**Method:** It uses the closed formula for the sum of an arithmetic series.

### `pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Call:** `int32_t rm_sequences_pyramidal(uint32_t s, uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint32_t` | dimensionless integer | Number of polygon sides | 3 to 2^32 - 1 |
| `n` | `uint64_t` | dimensionless integer | Number of layers | 0 to 2^64 - 1 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The s-gonal pyramidal number.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: s is less than 3. Use at least 3 sides.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_pyramidal(4, 3, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
14
```

**Method:** It sums the polygon layers with an exact formula.

### `polygonal_index`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Call:** `int32_t rm_sequences_polygonal_index(uint32_t s, uint64_t x, uint64_t * out, int32_t * found, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint32_t` | dimensionless integer | Number of polygon sides | 3 to 2^32 - 1 |
| `x` | `uint64_t` | dimensionless integer | Number to test | 0 to 2^64 - 1 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `found` | `int32_t *` | record or flag | Presence flag | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. `found = 1` when x is the n-th s-gonal number, and `found = 0` otherwise. `out` receives the index when `found` is 1. Both are 0 when absent.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: s is less than 3. Use at least 3 sides.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t found = 0;
    int32_t code = rm_sequences_polygonal_index(4, 25, &out, &found, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    if (found) printf("%jd\n", (intmax_t)out);
    else puts("absent");
    return EXIT_SUCCESS;
}
```

```text
5
```

**Method:** It solves the polygon formula for n and checks the answer.

### `partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Call:** `int32_t rm_sequences_partitions_into(uint64_t * out, size_t out_len, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Number of out elements | 0 to 417 terms |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. `out[n]` holds p(n), the number of partitions of n.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out[8] = {0};
    int32_t code = rm_sequences_partitions_into(out, 8, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    for (size_t i = 0; i < 8; ++i) {
        printf("%s%jd", i == 0 ? "" : ", ", (intmax_t)out[i]);
    }
    putchar('\n');
    return EXIT_SUCCESS;
}
```

```text
1, 1, 2, 3, 5, 7, 11, 15
```

**Method:** It adds each part size in turn, with exact sums.

### `distinct_partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Call:** `int32_t rm_sequences_distinct_partitions_into(uint64_t * out, size_t out_len, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Number of out elements | 0 to 792 terms |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. `out[n]` holds q(n), the number of partitions of n into different parts.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out[8] = {0};
    int32_t code = rm_sequences_distinct_partitions_into(out, 8, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    for (size_t i = 0; i < 8; ++i) {
        printf("%s%jd", i == 0 ? "" : ", ", (intmax_t)out[i]);
    }
    putchar('\n');
    return EXIT_SUCCESS;
}
```

```text
1, 1, 1, 2, 2, 3, 4, 5
```

**Method:** It adds each part size in turn, in reverse order, with exact sums.

### `is_prime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Call:** `int32_t rm_sequences_is_prime(uint64_t n, int32_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | dimensionless integer | Number to test | 0 to 2^64 - 1 |
| `out` | `int32_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `int32_t *`; unit: dimensionless integers. `out` is 1 for prime and 0 otherwise. The answer is exact for every unsigned 64-bit input.

**Errors:**

- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    int32_t out = 0;
    int32_t code = rm_sequences_is_prime(97, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
1
```

**Method:** It uses a fixed test that is correct for every unsigned 64-bit input.

### `next_prime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Call:** `int32_t rm_sequences_next_prime(uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | dimensionless integer | Number to test | 0 to 2^64 - 1; no larger prime fits above or at 18446744073709551557 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The smallest prime above n.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_next_prime(100, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
101
```

**Method:** It tests n+1, n+2 and so on until it finds a prime.

### `prev_prime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Call:** `int32_t rm_sequences_prev_prime(uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | dimensionless integer | Number to test | 3 to 2^64 - 1; smaller inputs give no_value |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The largest prime below n.

**Errors:**

- `RM_SEQUENCES_NO_VALUE`: n is at most 2. Use n >= 3.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_prev_prime(100, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
97
```

**Method:** It tests n-1, n-2 and so on down until it finds a prime.

### `primes_into`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Call:** `int32_t rm_sequences_primes_into(uint64_t * out, size_t out_len, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Number of out elements | 0 to SIZE_MAX; byte size must fit isize::MAX |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. `out[i]` holds the (i+1)-th prime, so `out[0]` is 2.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out[8] = {0};
    int32_t code = rm_sequences_primes_into(out, 8, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    for (size_t i = 0; i < 8; ++i) {
        printf("%s%jd", i == 0 ? "" : ", ", (intmax_t)out[i]);
    }
    putchar('\n');
    return EXIT_SUCCESS;
}
```

```text
2, 3, 5, 7, 11, 13, 17, 19
```

**Method:** It walks the primes in order with a prime test.

### `nth_prime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Call:** `int32_t rm_sequences_nth_prime(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | One-based prime index | 1 to 2^32 - 1 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The n-th prime.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: n is 0. Use n >= 1.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_nth_prime(10, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
29
```

**Method:** It walks the primes in order and counts them.

### `totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Call:** `int32_t rm_sequences_totient(uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | dimensionless integer | Number to test | 1 to 2^64 - 1 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. Euler's totient of n.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: n is 0. Use n >= 1.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_totient(36, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
12
```

**Method:** It splits n into prime factors and applies the product formula.

### `mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Call:** `int32_t rm_sequences_mobius(uint64_t n, int8_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | dimensionless integer | Number to test | 1 to 2^64 - 1 |
| `out` | `int8_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `int8_t *`; unit: dimensionless integers. The Moebius value: -1, 0 or 1.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: n is 0. Use n >= 1.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    int8_t out = 0;
    int32_t code = rm_sequences_mobius(30, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
-1
```

**Method:** It splits n into prime factors and looks at their powers.

### `divisor_count`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Call:** `int32_t rm_sequences_divisor_count(uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | dimensionless integer | Number to test | 1 to 2^64 - 1 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The number of divisors of n.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: n is 0. Use n >= 1.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_divisor_count(36, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
9
```

**Method:** It splits n into prime factors and multiplies the powers plus 1.

### `divisor_sigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Call:** `int32_t rm_sequences_divisor_sigma(uint32_t k, uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `uint32_t` | dimensionless integer | Power of each divisor | 0 to 2^32 - 1 |
| `n` | `uint64_t` | dimensionless integer | Number to test | 1 to 2^64 - 1 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The sum of d to the power k, over all divisors d of n.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: n is 0. Use n >= 1.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_divisor_sigma(1, 36, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
91
```

**Method:** It splits n into prime factors and multiplies the sum for each prime.

### `omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Call:** `int32_t rm_sequences_omega(uint64_t n, uint32_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | dimensionless integer | Number to test | 1 to 2^64 - 1 |
| `out` | `uint32_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint32_t *`; unit: dimensionless integers. The number of different prime factors.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: n is 0. Use n >= 1.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint32_t out = 0;
    int32_t code = rm_sequences_omega(12, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
2
```

**Method:** It splits n into prime factors and counts them once each.

### `big_omega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Call:** `int32_t rm_sequences_big_omega(uint64_t n, uint32_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | dimensionless integer | Number to test | 1 to 2^64 - 1 |
| `out` | `uint32_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint32_t *`; unit: dimensionless integers. The number of prime factors with repeats.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: n is 0. Use n >= 1.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint32_t out = 0;
    int32_t code = rm_sequences_big_omega(12, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
3
```

**Method:** It splits n into prime factors and adds the powers.

### `motzkin`

**In plain words:** Tells you the n-th Motzkin number, in 64 bits. Counts the paths of length n that never go below the start and use up, down and flat steps.

**Call:** `int32_t rm_sequences_motzkin(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1; large values overflow |
| `out` | `uint64_t *` | elements | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The Motzkin number for n.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result does not fit the result type. Use the `_u128` form or a smaller index.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_motzkin(10, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%ju\n", (uintmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
2188
```

**Method:** It adds terms with exact whole-number steps and checks every step.

### `motzkin_u128`

**In plain words:** Tells you the n-th Motzkin number, in 128 bits. Counts the paths of length n that never go below the start and use up, down and flat steps.

**Call:** `int32_t rm_sequences_motzkin_u128(uint32_t n, rm_sequences_u128 * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1; large values overflow |
| `out` | `rm_sequences_u128 *` | elements | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_u128 *`; unit: dimensionless integers. The Motzkin number for n.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result does not fit the result type. Use the `_u128` form or a smaller index.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_u128 out = 0;
    int32_t code = rm_sequences_motzkin_u128(10, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%ju\n", (uintmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
2188
```

**Method:** It adds terms with exact whole-number steps and checks every step.

### `schroeder_large`

**In plain words:** Tells you the n-th large Schroeder number, in 64 bits. Counts the paths from corner to corner of an n by n grid that use right, up and diagonal steps and stay on one side of the diagonal.

**Call:** `int32_t rm_sequences_schroeder_large(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1; large values overflow |
| `out` | `uint64_t *` | elements | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The large Schroeder number for n.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result does not fit the result type. Use the `_u128` form or a smaller index.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_schroeder_large(5, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%ju\n", (uintmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
394
```

**Method:** It adds terms with exact whole-number steps and checks every step.

### `schroeder_large_u128`

**In plain words:** Tells you the n-th large Schroeder number, in 128 bits. Counts the paths from corner to corner of an n by n grid that use right, up and diagonal steps and stay on one side of the diagonal.

**Call:** `int32_t rm_sequences_schroeder_large_u128(uint32_t n, rm_sequences_u128 * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1; large values overflow |
| `out` | `rm_sequences_u128 *` | elements | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_u128 *`; unit: dimensionless integers. The large Schroeder number for n.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result does not fit the result type. Use the `_u128` form or a smaller index.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_u128 out = 0;
    int32_t code = rm_sequences_schroeder_large_u128(5, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%ju\n", (uintmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
394
```

**Method:** It adds terms with exact whole-number steps and checks every step.

### `schroeder_small`

**In plain words:** Tells you the n-th small Schroeder number, in 64 bits. Counts the same paths as the large Schroeder number, without the paths that touch the diagonal early. It is half of the large number for n above 0.

**Call:** `int32_t rm_sequences_schroeder_small(uint32_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1; large values overflow |
| `out` | `uint64_t *` | elements | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The small Schroeder number for n.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result does not fit the result type. Use the `_u128` form or a smaller index.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_schroeder_small(5, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%ju\n", (uintmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
197
```

**Method:** It adds terms with exact whole-number steps and checks every step.

### `schroeder_small_u128`

**In plain words:** Tells you the n-th small Schroeder number, in 128 bits. Counts the same paths as the large Schroeder number, without the paths that touch the diagonal early. It is half of the large number for n above 0.

**Call:** `int32_t rm_sequences_schroeder_small_u128(uint32_t n, rm_sequences_u128 * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1; large values overflow |
| `out` | `rm_sequences_u128 *` | elements | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_u128 *`; unit: dimensionless integers. The small Schroeder number for n.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result does not fit the result type. Use the `_u128` form or a smaller index.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_u128 out = 0;
    int32_t code = rm_sequences_schroeder_small_u128(5, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%ju\n", (uintmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
197
```

**Method:** It adds terms with exact whole-number steps and checks every step.

### `zigzag`

**In plain words:** Tells you the n-th zigzag (up and down) number, in 64 bits. It counts the ways to order 1 to n so that the values go up and down in turn.

**Call:** `int32_t rm_sequences_zigzag(uint32_t n, rm_sequences_u128 * work, size_t work_len, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1; large values overflow |
| `work` | `rm_sequences_u128 *` | elements | Temporary storage | Required, aligned, valid and nonoverlapping; caller owns storage |
| `work_len` | `size_t` | elements | Number of work elements | At least 2 (n + 1); a shorter buffer gives `RM_SEQUENCES_INVALID_INPUT` named `work` |
| `out` | `uint64_t *` | elements | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The zigzag number for n.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result does not fit the result type. Use the `_u128` form or a smaller index.
- `RM_SEQUENCES_INVALID_INPUT`: The work buffer is too short. Ask the work-length function first and pass that many elements.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    rm_sequences_u128 work[22] = {0};
    int32_t code = rm_sequences_zigzag(10, work, 22, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%ju\n", (uintmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
50521
```

**Method:** It fills a table of row sums with exact steps.

### `zigzag_u128`

**In plain words:** Tells you the n-th zigzag (up and down) number, in 128 bits. It counts the ways to order 1 to n so that the values go up and down in turn.

**Call:** `int32_t rm_sequences_zigzag_u128(uint32_t n, rm_sequences_u128 * work, size_t work_len, rm_sequences_u128 * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1; large values overflow |
| `work` | `rm_sequences_u128 *` | elements | Temporary storage | Required, aligned, valid and nonoverlapping; caller owns storage |
| `work_len` | `size_t` | elements | Number of work elements | At least 2 (n + 1); a shorter buffer gives `RM_SEQUENCES_INVALID_INPUT` named `work` |
| `out` | `rm_sequences_u128 *` | elements | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_u128 *`; unit: dimensionless integers. The zigzag number for n.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result does not fit the result type. Use the `_u128` form or a smaller index.
- `RM_SEQUENCES_INVALID_INPUT`: The work buffer is too short. Ask the work-length function first and pass that many elements.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_u128 out = 0;
    rm_sequences_u128 work[22] = {0};
    int32_t code = rm_sequences_zigzag_u128(10, work, 22, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%ju\n", (uintmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
50521
```

**Method:** It fills a table of row sums with exact steps.

### `zigzag_work_len`

**In plain words:** Tells you how many work elements `zigzag` needs for n.

**Call:** `int32_t rm_sequences_zigzag_work_len(uint32_t n, size_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1 |
| `out` | `size_t *` | elements | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `size_t *`; unit: elements. It is 2 (n + 1).

**Errors:**

- `RM_SEQUENCES_PANIC` is the only other error.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    size_t out = 0;
    int32_t code = rm_sequences_zigzag_work_len(10, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%ju\n", (uintmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
22
```

**Method:** It computes 2 (n + 1).

### `bernoulli`

**In plain words:** Tells you the Bernoulli number B(n) as a fraction: a numerator and a denominator. Use B(1) = -1/2.

**Call:** `int32_t rm_sequences_bernoulli(uint32_t n, rm_sequences_u128 * work, size_t work_len, rm_sequences_i128 * numerator, rm_sequences_u128 * denominator, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Zero-based index | 0 to 38 give a result; larger values overflow |
| `work` | `rm_sequences_u128 *` | elements | Temporary storage | Required, aligned, valid and nonoverlapping; caller owns storage |
| `work_len` | `size_t` | elements | Number of work elements | At least 2 (n + 1); a shorter buffer gives `RM_SEQUENCES_INVALID_INPUT` named `work` |
| `numerator` | `rm_sequences_i128 *` | dimensionless integer | Numerator of B(n) | Required, aligned, valid; caller owns storage |
| `denominator` | `rm_sequences_u128 *` | dimensionless integer | Denominator of B(n), at least 1 | Required, aligned, valid; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `numerator` and `denominator` hold B(n) in lowest terms. For n = 4 the example shows -1/30.

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result does not fit the result type. Use the `_u128` form or a smaller index.
- `RM_SEQUENCES_INVALID_INPUT`: The work buffer is too short. Ask the work-length function first and pass that many elements.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_i128 num = 0;
    rm_sequences_u128 den = 0;
    rm_sequences_u128 work[10] = {0};
    int32_t code = rm_sequences_bernoulli(4, work, 10, &num, &den, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd/%ju\n", (intmax_t)num, (uintmax_t)den);
    return EXIT_SUCCESS;
}
```

```text
-1/30
```

**Method:** It links B(n) to the zigzag number with exact whole-number steps.

### `genocchi`

**In plain words:** Tells you the Genocchi number G(n). The numbers are whole and have a sign.

**Call:** `int32_t rm_sequences_genocchi(uint32_t n, rm_sequences_u128 * work, size_t work_len, rm_sequences_i128 * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | dimensionless integer | Index | 0 to 38 give a result; larger values overflow |
| `work` | `rm_sequences_u128 *` | elements | Temporary storage | Required, aligned, valid and nonoverlapping; caller owns storage |
| `work_len` | `size_t` | elements | Number of work elements | At least 2 (n + 1); a shorter buffer gives `RM_SEQUENCES_INVALID_INPUT` named `work` |
| `out` | `rm_sequences_i128 *` | elements | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_i128 *`; unit: dimensionless integers. G(n).

**Errors:**

- `RM_SEQUENCES_OVERFLOW`: The result does not fit the result type. Use the `_u128` form or a smaller index.
- `RM_SEQUENCES_INVALID_INPUT`: The work buffer is too short. Ask the work-length function first and pass that many elements.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_i128 out = 0;
    rm_sequences_u128 work[14] = {0};
    int32_t code = rm_sequences_genocchi(6, work, 14, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
-3
```

**Method:** It links G(n) to the zigzag number with exact whole-number steps.

### `prime_count_work_len`

**In plain words:** Tells you how many work elements `prime_count` needs for x.

**Call:** `int32_t rm_sequences_prime_count_work_len(uint64_t x, size_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `uint64_t` | dimensionless integer | Upper bound | 0 to 2^64 - 1 |
| `out` | `size_t *` | elements | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `size_t *`; unit: elements. It is 2 (floor(sqrt(x)) + 1).

**Errors:**

- `RM_SEQUENCES_PANIC` is the only other error.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    size_t out = 0;
    int32_t code = rm_sequences_prime_count_work_len(100, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%ju\n", (uintmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
22
```

**Method:** It takes the integer square root of x.

### `prime_count`

**In plain words:** Tells you how many primes are at most x.

**Call:** `int32_t rm_sequences_prime_count(uint64_t x, uint64_t * work, size_t work_len, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `uint64_t` | dimensionless integer | Upper bound | 0 to 2^64 - 1 |
| `work` | `uint64_t *` | elements | Temporary storage | Required, aligned, valid and nonoverlapping; caller owns storage |
| `work_len` | `size_t` | elements | Number of work elements | At least 2 (floor(sqrt(x)) + 1); a shorter buffer gives `RM_SEQUENCES_INVALID_INPUT` named `work` |
| `out` | `uint64_t *` | elements | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The count of primes up to x.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: The work buffer is too short. Ask the work-length function first and pass that many elements.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    uint64_t work[22] = {0};
    int32_t code = rm_sequences_prime_count(100, work, 22, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%ju\n", (uintmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
25
```

**Method:** It counts primes with a sieve over the square-root table that the work memory holds.

### `is_prime_u128`

**In plain words:** Tells you if a number up to 2^128 - 1 is prime. The answer is exact below 2^64.

**Call:** `int32_t rm_sequences_is_prime_u128(rm_sequences_u128 n, int32_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `rm_sequences_u128` | dimensionless integer | Number to test | 0 to 2^128 - 1 |
| `out` | `int32_t *` | code | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` is 0 for composite (exact), 1 for prime (exact, below 2^64) and 2 for probable prime (it passed the Baillie-PSW test; no composite that passes is known, but there is no proof).

**Errors:**


- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    int32_t out = 0;
    rm_sequences_u128 n = (((rm_sequences_u128)1) << 127) - 1;
    int32_t code = rm_sequences_is_prime_u128(n, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%d\n", (int)out);
    return EXIT_SUCCESS;
}
```

```text
2
```

**Method:** Trial division by small primes, then the Baillie-PSW test above 2^64.

### `factor`

**In plain words:** Gives the prime factors of a whole number, with the power of each prime.

**Call:** `int32_t rm_sequences_factor(uint64_t n, uint64_t * primes, uint32_t * exponents, size_t out_len, size_t * written, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | dimensionless integer | Number to split | 1 to 2^64 - 1 |
| `primes` | `uint64_t *` | elements | The primes in ascending order; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `exponents` | `uint32_t *` | elements | The power of each prime; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Entries in each of the two buffers | At least the number of distinct primes; 15 always suffices; a shorter buffer gives `RM_SEQUENCES_INVALID_INPUT` named `primes` |
| `written` | `size_t *` | elements | Number of primes written; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `primes` and `exponents` hold `written` entries; the product of each prime to its power is n. For n = 1, `written` is 0.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: n is 0, or the buffers are too short. Pass n of at least 1 and a larger buffer.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t primes[15] = {0};
    uint32_t exponents[15] = {0};
    size_t written = 0;
    size_t i;
    int32_t code = rm_sequences_factor(360, primes, exponents, 15, &written, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    for (i = 0; i < written; i++) printf("%ju^%u\n", (uintmax_t)primes[i], (unsigned)exponents[i]);
    return EXIT_SUCCESS;
}
```

```text
2^3
3^2
5^1
```

**Method:** Trial division by small primes, then the rho method of Pollard with the cycle search of Brent.

### `factor_u128`

**In plain words:** Gives the prime factors of a number up to 2^128 - 1. When the work limit stops it, the part that is not split comes back in `rest`.

**Call:** `int32_t rm_sequences_factor_u128(rm_sequences_u128 n, uint64_t max_steps, rm_sequences_u128 * primes, uint32_t * exponents, size_t out_len, size_t * written, rm_sequences_u128 * rest, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `rm_sequences_u128` | dimensionless integer | Number to split | 1 to 2^128 - 1 |
| `max_steps` | `uint64_t` | steps | Work limit of the rho method | 0 to 2^64 - 1 |
| `primes` | `rm_sequences_u128 *` | elements | The primes in ascending order; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `exponents` | `uint32_t *` | elements | The power of each prime; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Entries in each of the two buffers | At least the number of distinct primes; 40 always suffices; a shorter buffer gives `RM_SEQUENCES_INVALID_INPUT` named `primes` |
| `written` | `size_t *` | elements | Number of primes written; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `rest` | `rm_sequences_u128 *` | dimensionless integer | The part of n that is not split (1 when complete); written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `primes` and `exponents` hold `written` entries. Factors above 2^64 are probable primes.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: n is 0, or the buffers are too short. Pass n of at least 1 and a larger buffer.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_u128 primes[40] = {0};
    uint32_t exponents[40] = {0};
    rm_sequences_u128 rest = 0;
    size_t written = 0;
    int32_t code = rm_sequences_factor_u128(((rm_sequences_u128)1) << 100, 1000, primes, exponents, 40, &written, &rest, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%u^%u rest %u\n", (unsigned)primes[0], (unsigned)exponents[0], (unsigned)rest);
    return EXIT_SUCCESS;
}
```

```text
2^100 rest 1
```

**Method:** Trial division, the rho method of Pollard with the cycle search of Brent, and Baillie-PSW for the probable primes.

### `radical`

**In plain words:** Gives the product of the distinct primes that divide a whole number.

**Call:** `int32_t rm_sequences_radical(uint64_t n, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | dimensionless integer | Number | 1 to 2^64 - 1 |
| `out` | `uint64_t *` | dimensionless integer | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` is the radical of n.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: n is 0. Pass n of at least 1.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_radical(360, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%ju\n", (uintmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
30
```

**Method:** It factors n and multiplies the distinct primes.

### `abc_quality`

**In plain words:** Gives the quality of an abc triple: ln(c) divided by ln of the radical of a times b times c.

**Call:** `int32_t rm_sequences_abc_quality(uint64_t a, uint64_t b, uint64_t c, double * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `uint64_t` | dimensionless integer | First number | 1 to 2^64 - 1 |
| `b` | `uint64_t` | dimensionless integer | Second number | 1 to 2^64 - 1 |
| `c` | `uint64_t` | dimensionless integer | Third number; a + b = c | 1 to 2^64 - 1 |
| `out` | `double *` | dimensionless | Result storage; written only on success | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` is the quality; the Rust test checks 2 + 3^10 * 109 = 23^5 gives 1.62991168413 within 1e-10.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: a or b is 0, a and b share a prime, or c is not a + b. Pass a coprime triple with a + b = c.
- `RM_SEQUENCES_OVERFLOW`: a + b does not fit in `uint64_t`.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    double out = 0.0;
    int32_t code = rm_sequences_abc_quality(1, 8, 9, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%.4f\n", out);
    return EXIT_SUCCESS;
}
```

```text
1.2263
```

**Method:** It factors a, b and c and divides the two logarithms (a series of the atanh form).

### `binomial_transform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Call:** `int32_t rm_sequences_binomial_transform(const rm_sequences_i128 * a, size_t a_len, rm_sequences_i128 * out, size_t out_len, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_sequences_i128 *` | elements | Input terms | Required, aligned, valid and nonoverlapping; caller owns storage; At most 128 signed 128-bit terms |
| `a_len` | `size_t` | elements | Number of a elements | At most 128 signed 128-bit terms |
| `out` | `rm_sequences_i128 *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Number of out elements | At least the input element count |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_i128 *`; unit: dimensionless integers. `out` holds the transformed terms.

Only the first N output elements are terms. N is the input length.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: The input has more than 128 terms, or the output capacity is too short. Use at most 128 terms and output capacity >= N.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_i128 a[] = {1, 1, 1, 1};
    rm_sequences_i128 out[4] = {0};
    int32_t code = rm_sequences_binomial_transform(a, 4, out, 4, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    for (size_t i = 0; i < 4; ++i) {
        printf("%s%jd", i == 0 ? "" : ", ", (intmax_t)out[i]);
    }
    putchar('\n');
    return EXIT_SUCCESS;
}
```

```text
1, 2, 4, 8
```

**Method:** It sums each term with its binomial weight, with checked arithmetic.

### `inverse_binomial_transform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Call:** `int32_t rm_sequences_inverse_binomial_transform(const rm_sequences_i128 * a, size_t a_len, rm_sequences_i128 * out, size_t out_len, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_sequences_i128 *` | elements | Input terms | Required, aligned, valid and nonoverlapping; caller owns storage; At most 128 signed 128-bit terms |
| `a_len` | `size_t` | elements | Number of a elements | At most 128 signed 128-bit terms |
| `out` | `rm_sequences_i128 *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Number of out elements | At least the input element count |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_i128 *`; unit: dimensionless integers. `out` holds the original terms.

Only the first N output elements are terms. N is the input length.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: The input has more than 128 terms, or the output capacity is too short. Use at most 128 terms and output capacity >= N.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_i128 a[] = {1, 2, 4, 8};
    rm_sequences_i128 out[4] = {0};
    int32_t code = rm_sequences_inverse_binomial_transform(a, 4, out, 4, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    for (size_t i = 0; i < 4; ++i) {
        printf("%s%jd", i == 0 ? "" : ", ", (intmax_t)out[i]);
    }
    putchar('\n');
    return EXIT_SUCCESS;
}
```

```text
1, 1, 1, 1
```

**Method:** It sums each term with its binomial weight and an alternating sign.

### `mobius_transform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Call:** `int32_t rm_sequences_mobius_transform(const rm_sequences_i128 * a, size_t a_len, rm_sequences_i128 * out, size_t out_len, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_sequences_i128 *` | elements | Input terms | Required, aligned, valid and nonoverlapping; caller owns storage; Signed 128-bit terms, indexed from 1 |
| `a_len` | `size_t` | elements | Number of a elements | Signed 128-bit terms, indexed from 1 |
| `out` | `rm_sequences_i128 *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Number of out elements | At least the input element count |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_i128 *`; unit: dimensionless integers. `out` holds the transformed terms.

Only the first N output elements are terms. N is the input length.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: The output capacity is less than the input length N. Use output capacity >= N.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_i128 a[] = {1, 2, 3, 4};
    rm_sequences_i128 out[4] = {0};
    int32_t code = rm_sequences_mobius_transform(a, 4, out, 4, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    for (size_t i = 0; i < 4; ++i) {
        printf("%s%jd", i == 0 ? "" : ", ", (intmax_t)out[i]);
    }
    putchar('\n');
    return EXIT_SUCCESS;
}
```

```text
1, 1, 2, 2
```

**Method:** It sums each term with the Moebius value of the quotient.

### `inverse_mobius_transform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Call:** `int32_t rm_sequences_inverse_mobius_transform(const rm_sequences_i128 * a, size_t a_len, rm_sequences_i128 * out, size_t out_len, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_sequences_i128 *` | elements | Input terms | Required, aligned, valid and nonoverlapping; caller owns storage; Signed 128-bit terms, indexed from 1 |
| `a_len` | `size_t` | elements | Number of a elements | Signed 128-bit terms, indexed from 1 |
| `out` | `rm_sequences_i128 *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Number of out elements | At least the input element count |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_i128 *`; unit: dimensionless integers. `out` holds the summed terms.

Only the first N output elements are terms. N is the input length.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: The output capacity is less than the input length N. Use output capacity >= N.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_i128 a[] = {1, 1, 1, 1};
    rm_sequences_i128 out[4] = {0};
    int32_t code = rm_sequences_inverse_mobius_transform(a, 4, out, 4, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    for (size_t i = 0; i < 4; ++i) {
        printf("%s%jd", i == 0 ? "" : ", ", (intmax_t)out[i]);
    }
    putchar('\n');
    return EXIT_SUCCESS;
}
```

```text
1, 2, 2, 3
```

**Method:** It adds the terms at every divisor of each place.

### `euler_transform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Call:** `int32_t rm_sequences_euler_transform(const rm_sequences_i128 * a, size_t a_len, rm_sequences_i128 * out, size_t out_len, rm_sequences_i128 * work, size_t work_len, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_sequences_i128 *` | elements | Input terms | Required, aligned, valid and nonoverlapping; caller owns storage; Signed 128-bit terms, indexed from 1 |
| `a_len` | `size_t` | elements | Number of a elements | Signed 128-bit terms, indexed from 1 |
| `out` | `rm_sequences_i128 *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Number of out elements | At least the input element count |
| `work` | `rm_sequences_i128 *` | elements | Temporary storage capacity | Required, aligned, valid and nonoverlapping; caller owns storage |
| `work_len` | `size_t` | elements | Number of work elements | At least N elements |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_i128 *`; unit: dimensionless integers. `out[0]` holds the first output term (index 1).

Only the first N output elements are terms. N is the input length.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: The output or work capacity is less than the input length N. Use both capacities >= N.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_i128 a[] = {1, 1, 1, 1};
    rm_sequences_i128 out[4] = {0};
    rm_sequences_i128 work[4] = {0};
    int32_t code = rm_sequences_euler_transform(a, 4, out, 4, work, 4, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    for (size_t i = 0; i < 4; ++i) {
        printf("%s%jd", i == 0 ? "" : ", ", (intmax_t)out[i]);
    }
    putchar('\n');
    return EXIT_SUCCESS;
}
```

```text
1, 2, 3, 5
```

**Method:** It builds the output with a sum over divisors and an exact division.

### `inverse_euler_transform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Call:** `int32_t rm_sequences_inverse_euler_transform(const rm_sequences_i128 * b, size_t b_len, rm_sequences_i128 * out, size_t out_len, rm_sequences_i128 * work, size_t work_len, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `const rm_sequences_i128 *` | elements | Input terms | Required, aligned, valid and nonoverlapping; caller owns storage; Signed 128-bit terms, indexed from 1 |
| `b_len` | `size_t` | elements | Number of b elements | Signed 128-bit terms, indexed from 1 |
| `out` | `rm_sequences_i128 *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Number of out elements | At least the input element count |
| `work` | `rm_sequences_i128 *` | elements | Temporary storage capacity | Required, aligned, valid and nonoverlapping; caller owns storage |
| `work_len` | `size_t` | elements | Number of work elements | At least N elements |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_i128 *`; unit: dimensionless integers. `out[0]` holds the first recovered term (index 1).

Only the first N output elements are terms. N is the input length.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: The output or work capacity is less than the input length N. Use both capacities >= N.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_i128 b[] = {1, 2, 3, 5};
    rm_sequences_i128 out[4] = {0};
    rm_sequences_i128 work[4] = {0};
    int32_t code = rm_sequences_inverse_euler_transform(b, 4, out, 4, work, 4, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    for (size_t i = 0; i < 4; ++i) {
        printf("%s%jd", i == 0 ? "" : ", ", (intmax_t)out[i]);
    }
    putchar('\n');
    return EXIT_SUCCESS;
}
```

```text
1, 1, 1, 1
```

**Method:** It solves for each term in turn with exact arithmetic.

### `berlekamp_massey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Call:** `int32_t rm_sequences_berlekamp_massey(const uint64_t * seq, size_t seq_len, uint64_t p, uint64_t * out, size_t out_len, uint64_t * work, size_t work_len, size_t * written, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `const uint64_t *` | elements | Observed terms | Required, aligned, valid and nonoverlapping; caller owns storage; Each term is from 0 to p - 1 |
| `seq_len` | `size_t` | elements | Number of seq elements | Each term is from 0 to p - 1 |
| `p` | `uint64_t` | dimensionless integer | Modulus (divisor for remainders) | Prime, 2 to 2^64 - 1 |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Number of out elements | At least N = seq_len elements |
| `work` | `uint64_t *` | elements | Temporary storage capacity | Required, aligned, valid and nonoverlapping; caller owns storage |
| `work_len` | `size_t` | elements | Number of work elements | At least 2*N + 2 elements |
| `written` | `size_t *` | record or flag | Number of coefficients written | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The length L of the rule. The first L places of `out` hold its coefficients. `written` receives L. Only the first L elements of `out` are results.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: p is not prime, a term is at least p, or a capacity is too short. Use prime p, terms below p, output capacity >= N, and work capacity >= 2*N + 2.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t seq[] = {0, 1, 1, 2, 3, 5};
    uint64_t out[6] = {0};
    uint64_t work[14] = {0};
    size_t written = 0;
    int32_t code = rm_sequences_berlekamp_massey(seq, 6, 101, out, 6, work, 14, &written, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    for (size_t i = 0; i < written; ++i) {
        printf("%s%jd", i == 0 ? "" : ", ", (intmax_t)out[i]);
    }
    putchar('\n');
    return EXIT_SUCCESS;
}
```

```text
1, 1
```

**Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

### `guess_linear_recurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Call:** `int32_t rm_sequences_guess_linear_recurrence(const rm_sequences_i128 * seq, size_t seq_len, rm_sequences_i128 * out, size_t out_len, uint64_t * work, size_t work_len, size_t * written, int32_t * found, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `const rm_sequences_i128 *` | elements | Observed terms | Required, aligned, valid and nonoverlapping; caller owns storage; Signed 128-bit terms |
| `seq_len` | `size_t` | elements | Number of seq elements | Signed 128-bit terms |
| `out` | `rm_sequences_i128 *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `out_len` | `size_t` | elements | Number of out elements | At least N = seq_len elements |
| `work` | `uint64_t *` | elements | Temporary storage capacity | Required, aligned, valid and nonoverlapping; caller owns storage |
| `work_len` | `size_t` | elements | Number of work elements | At least 5*N + 2 elements |
| `written` | `size_t *` | record or flag | Number of coefficients written | Required, aligned, valid and nonoverlapping; caller owns storage |
| `found` | `int32_t *` | record or flag | Presence flag | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_i128 *`; unit: dimensionless integers. `found = 1` with `written = L` when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of `out` hold the coefficients. It gives `found = 0` when no such rule exists. `written` receives L. Only the first L elements of `out` are results. `found` is 1 for a rule; otherwise `found` and `written` are 0.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: A capacity is too short. Use output capacity >= N and work capacity >= 5*N + 2.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_i128 seq[] = {0, 1, 1, 2, 3, 5};
    rm_sequences_i128 out[6] = {0};
    uint64_t work[32] = {0};
    size_t written = 0;
    int32_t found = 0;
    int32_t code = rm_sequences_guess_linear_recurrence(seq, 6, out, 6, work, 32, &written, &found, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    if (!found) { puts("no rule"); return EXIT_SUCCESS; }
    for (size_t i = 0; i < written; ++i) {
        printf("%s%jd", i == 0 ? "" : ", ", (intmax_t)out[i]);
    }
    putchar('\n');
    return EXIT_SUCCESS;
}
```

```text
1, 1
```

**Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

### `linear_recurrence_nth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Call:** `int32_t rm_sequences_linear_recurrence_nth(const rm_sequences_i128 * coeffs, size_t coeffs_len, const rm_sequences_i128 * init, size_t init_len, uint64_t n, rm_sequences_i128 * work, size_t work_len, rm_sequences_i128 * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `const rm_sequences_i128 *` | elements | Rule coefficients, previous term first | Required, aligned, valid and nonoverlapping; caller owns storage; Nonempty, length L |
| `coeffs_len` | `size_t` | elements | Number of coeffs elements | Nonempty, length L |
| `init` | `const rm_sequences_i128 *` | elements | Initial terms | Required, aligned, valid and nonoverlapping; caller owns storage; Exactly L terms |
| `init_len` | `size_t` | elements | Number of init elements | Exactly L terms |
| `n` | `uint64_t` | dimensionless integer | Zero-based term index | 0 to 2^64 - 1 |
| `work` | `rm_sequences_i128 *` | elements | Temporary storage capacity | Required, aligned, valid and nonoverlapping; caller owns storage |
| `work_len` | `size_t` | elements | Number of work elements | At least L elements |
| `out` | `rm_sequences_i128 *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `rm_sequences_i128 *`; unit: dimensionless integers. The exact term a(n) as an `rm_sequences_i128`.

This method takes n steps. Use a modest index for this exact form.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: The coefficient list is empty, the initial list has a different length, or work is too short. Use L >= 1 coefficients, L initial terms, and work capacity >= L.
- `RM_SEQUENCES_OVERFLOW`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    rm_sequences_i128 coeffs[] = {1, 1};
    rm_sequences_i128 init[] = {0, 1};
    rm_sequences_i128 work[2] = {0};
    rm_sequences_i128 out = 0;
    int32_t code = rm_sequences_linear_recurrence_nth(coeffs, 2, init, 2, 10, work, 2, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
55
```

**Method:** It runs the rule n times with checked arithmetic.

### `linear_recurrence_nth_mod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Call:** `int32_t rm_sequences_linear_recurrence_nth_mod(const uint64_t * coeffs, size_t coeffs_len, const uint64_t * init, size_t init_len, uint64_t n, uint64_t p, uint64_t * work, size_t work_len, uint64_t * out, RmSequencesErrorDetail * detail);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `const uint64_t *` | elements | Rule coefficients, previous term first | Required, aligned, valid and nonoverlapping; caller owns storage; Nonempty, length L; each term from 0 to p - 1 |
| `coeffs_len` | `size_t` | elements | Number of coeffs elements | Nonempty, length L; each term from 0 to p - 1 |
| `init` | `const uint64_t *` | elements | Initial terms | Required, aligned, valid and nonoverlapping; caller owns storage; Exactly L terms; each from 0 to p - 1 |
| `init_len` | `size_t` | elements | Number of init elements | Exactly L terms; each from 0 to p - 1 |
| `n` | `uint64_t` | dimensionless integer | Zero-based term index | 0 to 2^64 - 1 |
| `p` | `uint64_t` | dimensionless integer | Modulus (divisor for remainders) | 2 to 2^64 - 1; need not be prime |
| `work` | `uint64_t *` | elements | Temporary storage capacity | Required, aligned, valid and nonoverlapping; caller owns storage |
| `work_len` | `size_t` | elements | Number of work elements | At least 4*L elements |
| `out` | `uint64_t *` | elements | Result storage; written only on success for scalars | Required, aligned, valid and nonoverlapping; caller owns storage |
| `detail` | `RmSequencesErrorDetail *` | record or flag | Error information | NULL allowed; caller owns storage; [fields](#errors) |

**Result:** Status `int32_t`. `out` has type `uint64_t *`; unit: dimensionless integers. The term a(n) modulo `p`.

**Errors:**

- `RM_SEQUENCES_INVALID_INPUT`: p is less than 2, a term is at least p, the lists have invalid lengths, or work is too short. Use p >= 2, all terms below p, L >= 1 coefficients, L initial terms, and work capacity >= 4*L.
- `RM_SEQUENCES_NULL_POINTER`: A required pointer is NULL. Supply valid caller-owned storage.
- `RM_SEQUENCES_PANIC / RM_SEQUENCES_UNKNOWN_ERROR`: An internal failure occurred. Report the call and the detail text.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    RmSequencesErrorDetail detail = {0};
    uint64_t coeffs[] = {1, 1};
    uint64_t init[] = {0, 1};
    uint64_t work[8] = {0};
    uint64_t out = 0;
    int32_t code = rm_sequences_linear_recurrence_nth_mod(coeffs, 2, init, 2, 100, 101, work, 8, &out, &detail);
    if (code != RM_SEQUENCES_OK) return EXIT_FAILURE;
    printf("%jd\n", (intmax_t)out);
    return EXIT_SUCCESS;
}
```

```text
0
```

**Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

### `error_kind`

**In plain words:** Gets the error kind from a full status code.

**Call:** `int32_t rm_sequences_error_kind(int32_t code);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | status | Encoded status | -2^31 to 2^31 - 1 |

**Result:** `int32_t`, unit: kind number, the low 8 bits.

**Errors:** None.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    printf("%jd\n", (intmax_t)rm_sequences_error_kind(257));
    return EXIT_SUCCESS;
}
```

```text
1
```

**Method:** It masks the low 8 bits.

### `error_kind_name`

**In plain words:** Gives the name of an error kind.

**Call:** `const char * rm_sequences_error_kind_name(int32_t code);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | status | Encoded status | -2^31 to 2^31 - 1 |

**Result:** `const char *`, unit: text, a static zero-terminated name. Do not free or modify it. Unknown kinds give `unknown`.

**Errors:** None.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    puts(rm_sequences_error_kind_name(257));
    return EXIT_SUCCESS;
}
```

```text
invalid_input
```

**Method:** It selects a fixed name for the low 8 bits.

### `version`

**In plain words:** Gives the version of the core library.

**Call:** `const char * rm_sequences_version(void);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | `void` | none | No arguments | none |

**Result:** `const char *`, unit: version text, a static zero-terminated string. Do not free or modify it.

**Errors:** None.

**Example:**

```c
#include "ricemath_sequences.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    puts(rm_sequences_version());
    return EXIT_SUCCESS;
}
```

```text
0.1.2
```

**Method:** It returns the fixed version string.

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
results. Scratch storage is temporary. The function sections above give the input rules and buffer lengths. An integer that does not fit the
selected output type, or a checked intermediate required by the method, yields
`OVERFLOW`; it is never wrapped or saturated.

### Threads

The library stores no error state. Independent calls may run on different threads
with separate output, work and detail storage. Do not access a call's mutable
storage concurrently. Read-only input may be shared when it cannot overlap any
mutable storage used by a call. Each thread reads its own detail directly;
no last-error lookup or thread-local error state is needed.

## Accuracy

Every successful result is exact. The largest observed integer error is 0.
Checks compare the C outputs with generated exact integers and with core outputs.
The reference integers come from the definitions and a second exact method.
Where available, the checks also compare values from SymPy.
There is no error tolerance. These checks are not a proof for all inputs.

## Prebuilt archives

Prebuilt archives are on the [releases page](https://github.com/ricemath/ricemath-sequences/releases).
A `v*` or `c-v*` tag starts the build.

Each archive is named `ricemath-sequences-capi-<version>-<target>.tar.gz`.
On Windows, the archive is `ricemath-sequences-capi-<version>-<target>.zip`.

The archives are, with the normal one first for each target:

| Archive | Target | Processor level |
| --- | --- | --- |
| `ricemath-sequences-capi-<version>-x86_64-unknown-linux-gnu` (recommended) | `x86_64-unknown-linux-gnu` | baseline |
| `ricemath-sequences-capi-<version>-aarch64-unknown-linux-gnu` | `aarch64-unknown-linux-gnu` | baseline |
| `ricemath-sequences-capi-<version>-x86_64-apple-darwin` | `x86_64-apple-darwin` | baseline |
| `ricemath-sequences-capi-<version>-aarch64-apple-darwin` | `aarch64-apple-darwin` | baseline |
| `ricemath-sequences-capi-<version>-x86_64-pc-windows-msvc` | `x86_64-pc-windows-msvc` | baseline |
| `ricemath-sequences-capi-<version>-aarch64-pc-windows-msvc` | `aarch64-pc-windows-msvc` | baseline |
| `ricemath-sequences-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | `x86_64-unknown-linux-gnu` | `x86-64-v3` |
| `ricemath-sequences-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | `x86_64-unknown-linux-gnu` | `x86-64-v4` |
| `ricemath-sequences-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | `x86_64-pc-windows-msvc` | `x86-64-v3` |
| `ricemath-sequences-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | `x86_64-pc-windows-msvc` | `x86-64-v4` |

Use the normal (baseline) archive unless you know that your processor has a higher level.
The results are the same bit for bit in every archive: the level builds do not use fused multiply-add.
A level archive is replayed against the baseline results before release.
If a release machine has no `x86-64-v4` processor, that archive is built and not run, and the release text says so.

To see the level of a Linux processor, run:

```
/lib64/ld-linux-x86-64.so.2 --help
```

The list at the end shows lines such as `x86-64-v3 (supported, searched)`.
A program stops on a processor below the level of its archive.

Each archive holds `include/ricemath_sequences.h`, the shared and static libraries in `lib/`, and the license files.

Each release has a `SHA256SUMS.txt` file.
Download it with the archives.
Then run this command in the same folder:

```
sha256sum -c SHA256SUMS.txt
```

Not in this language: `is_prime_u128`, `factor`, `factor_u128`, `radical`, `abc_quality`.

## Release notes

- **Unreleased C library:** All 38 sequence functions and 3 error/version helpers.
  The interface includes caller-owned error details, static linking and shared linking.
- **Current documentation:** Each function has a plain-language guide.

[Full release notes](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Help

[Report a problem or ask a question](https://github.com/ricemath/ricemath-sequences/issues).

## Technical notes

The C ABI is a thin layer over the Rust library. It has no formula of its own.
Generic unsigned functions use 64-bit results.
The header is generated from `capi/src/lib.rs`. Do not edit it by hand.

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

The gate compares the header with exported symbols.
It checks each example and checks static and shared linking.
The small examples cast results to `intmax_t` for printing.
That cast is suitable for the shown values. Print larger 128-bit values without narrowing them.

[The existing C99 example](https://github.com/ricemath/ricemath-sequences/blob/main/capi/examples/example.c) calls five modules.
Its small results use `double` only to print with `%.15g`.
It checks status before using a result. Its checked output is:

<!-- expected output of capi/examples/example.c -->
```text
fibonacci(10) = 55
binomial(10, 3) = 120
factorial(6) = 720
totient(36) = 12
next_prime(100) = 101
totient(0): code=257 kind=1 name=invalid_input position=0 field=n reason=must be positive
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
