# ricemath-sequences, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md)

## In plain words

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type that you chose, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

Students, teachers, programmers and puzzle fans use it. Anyone who needs exact counting numbers can use it.

Example: `binomial(12, 5)` gives 792. This is the number of ways to pick 5 players from 12.

Excel gets 38 functions in the `SEQUENCES` namespace. You type them in a cell as `=SEQUENCES.NAME(...)`.

## Install

No Office store or registry holds this add-in yet. Build it from a checkout of the repository. There are two add-ins. Choose one, and load only one in a workbook:

- **Office add-in** (Office.js): works in Excel on the web, on Mac and on Windows. It is the main page with every function, and it is this page.
- **XLL add-in**: a native add-in for 64-bit Excel for Windows only. It needs no web server and runs the functions through the native C library. Its install steps are in [the XLL page](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel-xll.md).

Supported: Excel with Office.js (web, Mac, Windows) for the Office add-in, and 64-bit desktop Excel for Windows for the XLL.
There is no import line. Load one add-in, then type formulas in cells.

### Build and sideload

These are **owner steps**, not run by the gate as an Excel sideload. The gate builds
and checks files locally; it neither starts an HTTPS server nor opens Excel.
Use Node 22 or later with TypeScript available on `PATH`. Install the host tools
as described below before the build. The Rust wasm target must also be installed.

1. From the repository root, build and stage the wasm module:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-sequences-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_sequences_wasm.wasm target/wasm/ricemath_sequences_wasm.wasm
   ```

2. Build the add-in layout:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, using
   a locally trusted certificate. The manifest URLs beginning with
   `https://localhost:3000/` are sideload placeholders, not a deployed service.
   Preserve the directory layout so `/excel/src/functions.html`,
   `/excel/src/register.js`, `/excel/generated/functions.json`, and the adjacent
   wasm module resolve. The page also needs access to the hosted Office.js script.
4. In an Excel host that supports CustomFunctionsRuntime and SharedRuntime, use
   **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. The menu availability depends on the host
   and the owner's add-in policy. Enter `=SEQUENCES.FIBONACCI(10)` to check loading.
5. The online manifest validation is a separate owner check, outside the offline gate:

   ```sh
   office-addin-manifest validate target/excel/dist/excel/manifest.xml
   ```

   The owner supplies that validation tool separately. The local manifest checker
   checks the project's XML subset, namespace, version and resource paths; it is
   not a substitute for online validation or an Excel host check.

## Quick start

Type this formula in a cell:

```text
=SEQUENCES.TOTIENT(36)
```

Printed result (the cell shows):

```text
12
```

This formula shows an error cell:

```text
=SEQUENCES.TOTIENT(0)
```

Printed result (the cell shows the error and its hover message):

```text
#NUM!: n: integer out of range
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

The function sections below describe the Office add-in. The XLL uses the same
formula names and argument order. These XLL differences apply to the listed functions:

| Functions | XLL difference |
|---|---|
| All functions | Inputs and results are doubles. Large results can round. The XLL does not return exact digit text. |
| All array functions | Results fill a row. A zero-length row gives `#NUM!`. |
| All functions with `out` or `work` | Each length is at most 128. Keep the minimum lengths in each function section. |
| All functions with range inputs | Each range has 1 through 128 numeric cells. Invalid range contents give `#VALUE!`. |
| Transforms, `GUESS_LINEAR_RECURRENCE`, `LINEAR_RECURRENCE_NTH` | Each signed input term must be an integer strictly between -9e18 and 9e18. |
| `FIBONACCI_INDEX` | The largest input is 2^64 - 2048. |
| `IS_PRIME` | The result is numeric 1 or 0. |

For the Office add-in, a range can be a reference such as `A1:A6`, or an array
constant such as `{0;1;1;2;3;5}`. For example, replace the `seq` constant in a
recurrence example with `A1:A6` after entering those terms in the cells.
The `out` and `work` arguments are counts of storage places. They are numbers,
not output cell references. A result array fills nearby empty cells; Excel calls
this a spill. Clear those cells if Excel reports `#SPILL!`.

Click a name to read its section.

| Formula | Rust function |
|---|---|
| [`=SEQUENCES.BELL`](#bell) | `bell` |
| [`=SEQUENCES.BERLEKAMP_MASSEY`](#berlekamp_massey) | `berlekamp_massey` |
| [`=SEQUENCES.BERNOULLI`](#bernoulli) | `bernoulli` |
| [`=SEQUENCES.BIG_OMEGA`](#big_omega) | `big_omega` |
| [`=SEQUENCES.BINOMIAL`](#binomial) | `binomial` |
| [`=SEQUENCES.BINOMIAL_TRANSFORM`](#binomial_transform) | `binomial_transform` |
| [`=SEQUENCES.CATALAN`](#catalan) | `catalan` |
| [`=SEQUENCES.DISTINCT_PARTITIONS_INTO`](#distinct_partitions_into) | `distinct_partitions_into` |
| [`=SEQUENCES.DIVISOR_COUNT`](#divisor_count) | `divisor_count` |
| [`=SEQUENCES.DIVISOR_SIGMA`](#divisor_sigma) | `divisor_sigma` |
| [`=SEQUENCES.DOUBLE_FACTORIAL`](#double_factorial) | `double_factorial` |
| [`=SEQUENCES.EULER_TRANSFORM`](#euler_transform) | `euler_transform` |
| [`=SEQUENCES.FACTORIAL`](#factorial) | `factorial` |
| [`=SEQUENCES.FIBONACCI`](#fibonacci) | `fibonacci` |
| [`=SEQUENCES.FIBONACCI_INDEX`](#fibonacci_index) | `fibonacci_index` |
| [`=SEQUENCES.FIBONACCI_INTO`](#fibonacci_into) | `fibonacci_into` |
| [`=SEQUENCES.GENOCCHI`](#genocchi) | `genocchi` |
| [`=SEQUENCES.GUESS_LINEAR_RECURRENCE`](#guess_linear_recurrence) | `guess_linear_recurrence` |
| [`=SEQUENCES.INVERSE_BINOMIAL_TRANSFORM`](#inverse_binomial_transform) | `inverse_binomial_transform` |
| [`=SEQUENCES.INVERSE_EULER_TRANSFORM`](#inverse_euler_transform) | `inverse_euler_transform` |
| [`=SEQUENCES.INVERSE_MOBIUS_TRANSFORM`](#inverse_mobius_transform) | `inverse_mobius_transform` |
| [`=SEQUENCES.IS_PRIME`](#is_prime) | `is_prime` |
| [`=SEQUENCES.LINEAR_RECURRENCE_NTH`](#linear_recurrence_nth) | `linear_recurrence_nth` |
| [`=SEQUENCES.LINEAR_RECURRENCE_NTH_MOD`](#linear_recurrence_nth_mod) | `linear_recurrence_nth_mod` |
| [`=SEQUENCES.LUCAS`](#lucas) | `lucas` |
| [`=SEQUENCES.MOBIUS`](#mobius) | `mobius` |
| [`=SEQUENCES.MOBIUS_TRANSFORM`](#mobius_transform) | `mobius_transform` |
| [`=SEQUENCES.MOTZKIN`](#motzkin) | `motzkin` |
| [`=SEQUENCES.MOTZKIN_U128`](#motzkin_u128) | `motzkin_u128` |
| [`=SEQUENCES.NEXT_PRIME`](#next_prime) | `next_prime` |
| [`=SEQUENCES.NTH_PRIME`](#nth_prime) | `nth_prime` |
| [`=SEQUENCES.OMEGA`](#omega) | `omega` |
| [`=SEQUENCES.PARTITIONS_INTO`](#partitions_into) | `partitions_into` |
| [`=SEQUENCES.POLYGONAL`](#polygonal) | `polygonal` |
| [`=SEQUENCES.POLYGONAL_INDEX`](#polygonal_index) | `polygonal_index` |
| [`=SEQUENCES.PREV_PRIME`](#prev_prime) | `prev_prime` |
| [`=SEQUENCES.PRIMES_INTO`](#primes_into) | `primes_into` |
| [`=SEQUENCES.PRIME_COUNT`](#prime_count) | `prime_count` |
| [`=SEQUENCES.PRIME_COUNT_WORK_LEN`](#prime_count_work_len) | `prime_count_work_len` |
| [`=SEQUENCES.PYRAMIDAL`](#pyramidal) | `pyramidal` |
| [`=SEQUENCES.SCHROEDER_LARGE`](#schroeder_large) | `schroeder_large` |
| [`=SEQUENCES.SCHROEDER_LARGE_U128`](#schroeder_large_u128) | `schroeder_large_u128` |
| [`=SEQUENCES.SCHROEDER_SMALL`](#schroeder_small) | `schroeder_small` |
| [`=SEQUENCES.SCHROEDER_SMALL_U128`](#schroeder_small_u128) | `schroeder_small_u128` |
| [`=SEQUENCES.STIRLING1`](#stirling1) | `stirling1` |
| [`=SEQUENCES.STIRLING2`](#stirling2) | `stirling2` |
| [`=SEQUENCES.SUBFACTORIAL`](#subfactorial) | `subfactorial` |
| [`=SEQUENCES.TOTIENT`](#totient) | `totient` |
| [`=SEQUENCES.ZIGZAG`](#zigzag) | `zigzag` |
| [`=SEQUENCES.ZIGZAG_U128`](#zigzag_u128) | `zigzag_u128` |
| [`=SEQUENCES.ZIGZAG_WORK_LEN`](#zigzag_work_len) | `zigzag_work_len` |

### `bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

- **Call:** `=SEQUENCES.BELL(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the number of items to group | Integer index or count, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The Bell number B(n). The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.BELL(6)
```

Printed result (one line for each cell, top to bottom):

```text
203
```

- **Method:** It builds a triangle of sums, row by row, and reads the last entry.

### `berlekamp_massey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

- **Call:** `=SEQUENCES.BERLEKAMP_MASSEY(seq, p, out, work)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | range of cells | none (dimensionless) | the terms of the list | Integer residue range, row by row; each value from 0 through p - 1. |
| `p` | cell or number | none (dimensionless) | the modulus | Integer prime, 2 through 2^64 - 1; largest Excel input 2^64 - 2048. |
| `out` | cell or number | none (dimensionless) | the buffer length | Integer buffer length, at least the number N of residues, at most 16777216. |
| `work` | cell or number | none (dimensionless) | the scratch length | Integer scratch length, at least 2 N + 2, at most 16777216. |

- **Result:** A column of numbers or exact digit text. The coefficients of the shortest recurrence, in order. The number of coefficients is its order L. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use a prime p. Each residue must be less than p. Supply the output and scratch lengths shown in the table.
- **Example:**

```text
=SEQUENCES.BERLEKAMP_MASSEY({1,1,2,3,5,8,13,21}, 1009, 8, 100)
```

Printed result (one line for each cell, top to bottom):

```text
1
1
```

- **Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

### `big_omega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

- **Call:** `=SEQUENCES.BIG_OMEGA(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index or the number to test | Integer count, 1 through 2^64 - 1; largest Excel input 2^64 - 2048. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The number of prime factors with repeats. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n greater than zero.
- **Example:**

```text
=SEQUENCES.BIG_OMEGA(360)
```

Printed result (one line for each cell, top to bottom):

```text
6
```

- **Method:** It splits n into prime factors and adds the powers.

### `binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

- **Call:** `=SEQUENCES.BINOMIAL(n, k)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the size of the set | Integer index or count, 0 through 2^64 - 1; largest Excel input 2^64 - 2048. |
| `k` | cell or number | none (dimensionless) | the number to choose | Integer index or count, 0 through 2^64 - 1; largest Excel input 2^64 - 2048. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The binomial coefficient C(n, k). The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.BINOMIAL(12, 5)
```

Printed result (one line for each cell, top to bottom):

```text
792
```

- **Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

### `binomial_transform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

- **Call:** `=SEQUENCES.BINOMIAL_TRANSFORM(a, out)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of cells | none (dimensionless) | the terms of the input list | Integer range in i128, row by row, at most 128 terms. |
| `out` | cell or number | none (dimensionless) | the buffer length | Integer output length, at least the input length, at most 16777216. |

- **Result:** A column of numbers or exact digit text. The transformed terms, starting at index 0. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use at most 128 terms. Supply the output and scratch lengths shown in the table.
  - `#VALUE!`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.BINOMIAL_TRANSFORM({1,1,1,1,1}, 5)
```

Printed result (one line for each cell, top to bottom):

```text
1
2
4
8
16
```

- **Method:** It sums each term with its binomial weight, with checked arithmetic.

### `catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

- **Call:** `=SEQUENCES.CATALAN(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the zero-based Catalan index | Integer index or count, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The Catalan number C(n). The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.CATALAN(10)
```

Printed result (one line for each cell, top to bottom):

```text
16796
```

- **Method:** It builds each term from the term before it with an exact division.

### `distinct_partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

- **Call:** `=SEQUENCES.DISTINCT_PARTITIONS_INTO(out)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | cell or number | none (dimensionless) | the buffer length | Integer term count, 0 through 16777216; u64 holds at most 792 terms. |

- **Result:** A column of numbers or exact digit text. The counts q(0), q(1), and so on. Each count uses distinct positive parts. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.DISTINCT_PARTITIONS_INTO(8)
```

Printed result (one line for each cell, top to bottom):

```text
1
1
1
2
2
3
4
5
```

- **Method:** It adds each part size in turn, in reverse order, with exact sums.

### `divisor_count`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

- **Call:** `=SEQUENCES.DIVISOR_COUNT(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index or the number to test | Integer count, 1 through 2^64 - 1 (largest Excel input 2^64 - 2048). |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The number of divisors of n. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n greater than zero.
- **Example:**

```text
=SEQUENCES.DIVISOR_COUNT(36)
```

Printed result (one line for each cell, top to bottom):

```text
9
```

- **Method:** It splits n into prime factors and multiplies the powers plus 1.

### `divisor_sigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

- **Call:** `=SEQUENCES.DIVISOR_SIGMA(k, n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | cell or number | none (dimensionless) | the exponent of each divisor | Dimensionless integer exponent, 0 through 4294967295. |
| `n` | cell or number | none (dimensionless) | the positive number whose divisors to sum | Integer count, 1 through 2^64 - 1 (largest Excel input 2^64 - 2048). |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The sum of d to the power k, over all divisors d of n. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n greater than zero.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.DIVISOR_SIGMA(1, 12)
```

Printed result (one line for each cell, top to bottom):

```text
28
```

- **Method:** It splits n into prime factors and multiplies the sum for each prime.

### `double_factorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

- **Call:** `=SEQUENCES.DOUBLE_FACTORIAL(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the first factor, followed by n - 2, n - 4, and so on | Integer index or count, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. n!! The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.DOUBLE_FACTORIAL(9)
```

Printed result (one line for each cell, top to bottom):

```text
945
```

- **Method:** It multiplies every second number with checked arithmetic.

### `euler_transform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

- **Call:** `=SEQUENCES.EULER_TRANSFORM(a, out, work)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of cells | none (dimensionless) | the terms of the input list | Integer range in i128, row by row, indexed from one. |
| `out` | cell or number | none (dimensionless) | the buffer length | Integer output length, at least the input length, at most 16777216. |
| `work` | cell or number | none (dimensionless) | the scratch length | Integer scratch length, at least the input length, at most 16777216. |

- **Result:** A column of numbers or exact digit text. The transformed terms, starting at index 1. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Supply the output and scratch lengths shown in the table.
  - `#VALUE!`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.EULER_TRANSFORM({1,1,1,1,1}, 5, 100)
```

Printed result (one line for each cell, top to bottom):

```text
1
2
3
5
7
```

- **Method:** It builds the output with a sum over divisors and an exact division.

### `factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

- **Call:** `=SEQUENCES.FACTORIAL(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the number of items to arrange | Integer index or count, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. n! The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.FACTORIAL(10)
```

Printed result (one line for each cell, top to bottom):

```text
3628800
```

- **Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

### `fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

- **Call:** `=SEQUENCES.FIBONACCI(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the zero-based Fibonacci index | Integer index or count, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The Fibonacci number F(n). The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.FIBONACCI(10)
```

Printed result (one line for each cell, top to bottom):

```text
55
```

- **Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `fibonacci_index`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

- **Call:** `=SEQUENCES.FIBONACCI_INDEX(x)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | cell or number | none (dimensionless) | the value to look up | Integer value, 0 through 2^128 - 1; largest Excel input 2^128 - 2^75. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The index n of x. A missing index gives #NUM!. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#NUM!`: no index or recurrence exists for these inputs. Check the value or supply more terms.
- **Example:**

```text
=SEQUENCES.FIBONACCI_INDEX(55)
```

Printed result (one line for each cell, top to bottom):

```text
10
```

- **Method:** It walks up the Fibonacci numbers until it reaches or passes x.

### `fibonacci_into`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

- **Call:** `=SEQUENCES.FIBONACCI_INTO(out)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | cell or number | none (dimensionless) | the buffer length | Integer term count, 0 through 16777216; u64 holds at most 94 terms. |

- **Result:** A column of numbers or exact digit text. The terms F(0), F(1), and so on. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.FIBONACCI_INTO(8)
```

Printed result (one line for each cell, top to bottom):

```text
0
1
1
2
3
5
8
13
```

- **Method:** It adds the two previous terms along the buffer.

### `guess_linear_recurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

- **Call:** `=SEQUENCES.GUESS_LINEAR_RECURRENCE(seq, out, work)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | range of cells | none (dimensionless) | the terms of the list | Integer range in i128, row by row. |
| `out` | cell or number | none (dimensionless) | the buffer length | Integer coefficient buffer length, at least N terms, at most 16777216. |
| `work` | cell or number | none (dimensionless) | the scratch length | Integer scratch length, at least 5 N + 2, at most 16777216. |

- **Result:** A column of numbers or exact digit text. The recurrence coefficients, in order. No rule gives #NUM!. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Supply the output and scratch lengths shown in the table.
  - `#VALUE!`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
  - `#NUM!`: no index or recurrence exists for these inputs. Check the value or supply more terms.
- **Example:**

```text
=SEQUENCES.GUESS_LINEAR_RECURRENCE({1,1,2,3,5,8,13,21}, 8, 100)
```

Printed result (one line for each cell, top to bottom):

```text
1
1
```

- **Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

### `inverse_binomial_transform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

- **Call:** `=SEQUENCES.INVERSE_BINOMIAL_TRANSFORM(a, out)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of cells | none (dimensionless) | the terms of the input list | Integer range in i128, row by row, at most 128 terms. |
| `out` | cell or number | none (dimensionless) | the buffer length | Integer output length, at least the input length, at most 16777216. |

- **Result:** A column of numbers or exact digit text. The recovered terms, starting at index 0. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use at most 128 terms. Supply the output and scratch lengths shown in the table.
  - `#VALUE!`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.INVERSE_BINOMIAL_TRANSFORM({1,3,9,27,81}, 5)
```

Printed result (one line for each cell, top to bottom):

```text
1
2
4
8
16
```

- **Method:** It sums each term with its binomial weight and an alternating sign.

### `inverse_euler_transform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

- **Call:** `=SEQUENCES.INVERSE_EULER_TRANSFORM(b, out, work)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | range of cells | none (dimensionless) | the terms of the input list | Integer range in i128, row by row, indexed from one. |
| `out` | cell or number | none (dimensionless) | the buffer length | Integer output length, at least the input length, at most 16777216. |
| `work` | cell or number | none (dimensionless) | the scratch length | Integer scratch length, at least the input length, at most 16777216. |

- **Result:** A column of numbers or exact digit text. The recovered terms, starting at index 1. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Supply the output and scratch lengths shown in the table.
  - `#VALUE!`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.INVERSE_EULER_TRANSFORM({1,2,4,8,14}, 5, 100)
```

Printed result (one line for each cell, top to bottom):

```text
1
1
2
3
4
```

- **Method:** It solves for each term in turn with exact arithmetic.

### `inverse_mobius_transform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

- **Call:** `=SEQUENCES.INVERSE_MOBIUS_TRANSFORM(a, out)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of cells | none (dimensionless) | the terms of the input list | Integer range in i128, row by row, indexed from one. |
| `out` | cell or number | none (dimensionless) | the buffer length | Integer output length, at least the input length, at most 16777216. |

- **Result:** A column of numbers or exact digit text. The divisor sums, starting at index 1. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Supply the output and scratch lengths shown in the table.
  - `#VALUE!`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.INVERSE_MOBIUS_TRANSFORM({1,3,4,7,6,12}, 6)
```

Printed result (one line for each cell, top to bottom):

```text
1
4
5
11
7
20
```

- **Method:** It adds the terms at every divisor of each place.

### `is_prime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

- **Call:** `=SEQUENCES.IS_PRIME(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the number to test | Integer value, 0 through 2^64 - 1; largest Excel input 2^64 - 2048. |

- **Result:** TRUE for a prime number, or FALSE otherwise. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
- **Example:**

```text
=SEQUENCES.IS_PRIME(97)
```

Printed result (one line for each cell, top to bottom):

```text
TRUE
```

- **Method:** It uses a fixed test that is correct for every `u64`.

### `linear_recurrence_nth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

- **Call:** `=SEQUENCES.LINEAR_RECURRENCE_NTH(coeffs, init, n, work)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | range of cells | none (dimensionless) | the coefficients of the rule | Nonempty integer coefficient range in i128, row by row, length L. |
| `init` | range of cells | none (dimensionless) | the first terms | Integer initial term range in i128, row by row, exactly L terms. |
| `n` | cell or number | none (dimensionless) | the index or the number to test | Integer index, 0 through 2^64 - 1; largest Excel input 2^64 - 2048. |
| `work` | cell or number | none (dimensionless) | the scratch length | Integer scratch length, at least L, at most 16777216. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The term at index n of the recurrence. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use nonempty coefficients and the same number of initial terms. Supply the output and scratch lengths shown in the table.
  - `#VALUE!`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.LINEAR_RECURRENCE_NTH({1,1}, {0,1}, 10, 100)
```

Printed result (one line for each cell, top to bottom):

```text
55
```

- **Method:** It runs the rule n times with checked arithmetic.

### `linear_recurrence_nth_mod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

- **Call:** `=SEQUENCES.LINEAR_RECURRENCE_NTH_MOD(coeffs, init, n, p, work)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | range of cells | none (dimensionless) | the coefficients of the rule | Nonempty integer residue range, row by row, 0 through p - 1, length L. |
| `init` | range of cells | none (dimensionless) | the first terms | Integer residue range, row by row, 0 through p - 1, exactly L terms. |
| `n` | cell or number | none (dimensionless) | the index or the number to test | Integer index, 0 through 2^64 - 1; largest Excel input 2^64 - 2048. |
| `p` | cell or number | none (dimensionless) | the modulus | Integer modulus, 2 through 2^64 - 1; largest Excel input 2^64 - 2048. |
| `work` | cell or number | none (dimensionless) | the scratch length | Integer scratch length, at least 4 L, at most 16777216. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The remainder of the term at index n after division by p. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use p at least 2, nonempty coefficients, and equally many initial terms. Each residue must be less than p. Supply the output and scratch lengths shown in the table.
- **Example:**

```text
=SEQUENCES.LINEAR_RECURRENCE_NTH_MOD({1,1}, {0,1}, 10, 7, 100)
```

Printed result (one line for each cell, top to bottom):

```text
6
```

- **Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

### `lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

- **Call:** `=SEQUENCES.LUCAS(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the zero-based Lucas index | Integer index, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The Lucas number L(n). The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.LUCAS(10)
```

Printed result (one line for each cell, top to bottom):

```text
123
```

- **Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

- **Call:** `=SEQUENCES.MOBIUS(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index or the number to test | Integer count, 1 through 2^64 - 1 (largest Excel input 2^64 - 2048). |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The Moebius value: -1, 0 or 1. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n greater than zero.
- **Example:**

```text
=SEQUENCES.MOBIUS(30)
```

Printed result (one line for each cell, top to bottom):

```text
-1
```

- **Method:** It splits n into prime factors and looks at their powers.

### `mobius_transform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

- **Call:** `=SEQUENCES.MOBIUS_TRANSFORM(a, out)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of cells | none (dimensionless) | the terms of the input list | Integer range in i128, row by row, indexed from one. |
| `out` | cell or number | none (dimensionless) | the buffer length | Integer output length, at least the input length, at most 16777216. |

- **Result:** A column of numbers or exact digit text. The transformed terms, starting at index 1. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Supply the output and scratch lengths shown in the table.
  - `#VALUE!`: a result or checked intermediate value does not fit the signed 128-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.MOBIUS_TRANSFORM({1,2,3,4,5,6}, 6)
```

Printed result (one line for each cell, top to bottom):

```text
1
1
2
2
4
2
```

- **Method:** It sums each term with the Moebius value of the quotient.

### `next_prime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

- **Call:** `=SEQUENCES.NEXT_PRIME(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the value below the required prime | Integer value, 0 through 2^64 - 1; largest Excel input 2^64 - 2048. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The smallest prime above n. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.NEXT_PRIME(100)
```

Printed result (one line for each cell, top to bottom):

```text
101
```

- **Method:** It tests n+1, n+2 and so on until it finds a prime.

### `nth_prime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

- **Call:** `=SEQUENCES.NTH_PRIME(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the prime index, starting at 1 | Integer index, 1 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The n-th prime. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n at least 1.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.NTH_PRIME(10)
```

Printed result (one line for each cell, top to bottom):

```text
29
```

- **Method:** It walks the primes in order and counts them.

### `omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

- **Call:** `=SEQUENCES.OMEGA(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index or the number to test | Integer count, 1 through 2^64 - 1; largest Excel input 2^64 - 2048. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The number of different prime factors. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n greater than zero.
- **Example:**

```text
=SEQUENCES.OMEGA(360)
```

Printed result (one line for each cell, top to bottom):

```text
3
```

- **Method:** It splits n into prime factors and counts them once each.

### `partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

- **Call:** `=SEQUENCES.PARTITIONS_INTO(out)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | cell or number | none (dimensionless) | the buffer length | Integer term count, 0 through 16777216; u64 holds at most 417 terms. |

- **Result:** A column of numbers or exact digit text. The counts p(0), p(1), and so on. Each count uses positive parts, with repeats allowed. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.PARTITIONS_INTO(8)
```

Printed result (one line for each cell, top to bottom):

```text
1
1
2
3
5
7
11
15
```

- **Method:** It adds each part size in turn, with exact sums.

### `polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

- **Call:** `=SEQUENCES.POLYGONAL(s, n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | cell or number | none (dimensionless) | the number of sides | Integer side count, 3 through 4294967295. |
| `n` | cell or number | none (dimensionless) | the zero-based polygonal index | Integer index or count, 0 through 2^64 - 1; largest Excel input 2^64 - 2048. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The n-th s-gonal number. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use s at least 3.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.POLYGONAL(5, 4)
```

Printed result (one line for each cell, top to bottom):

```text
22
```

- **Method:** It uses the closed formula for the sum of an arithmetic series.

### `polygonal_index`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

- **Call:** `=SEQUENCES.POLYGONAL_INDEX(s, x)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | cell or number | none (dimensionless) | the number of sides | Integer side count, 3 through 4294967295. |
| `x` | cell or number | none (dimensionless) | the value to look up | Integer value, 0 through 2^64 - 1; largest Excel input 2^64 - 2048. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The index n of x. A missing index gives #NUM!. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use s at least 3.
  - `#NUM!`: no index or recurrence exists for these inputs. Check the value or supply more terms.
- **Example:**

```text
=SEQUENCES.POLYGONAL_INDEX(3, 10)
```

Printed result (one line for each cell, top to bottom):

```text
4
```

- **Method:** It solves the polygon formula for n and checks the answer.

### `prev_prime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

- **Call:** `=SEQUENCES.PREV_PRIME(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the value above the required prime | Integer value, 0 through 2^64 - 1; largest Excel input 2^64 - 2048. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The largest prime below n. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#NUM!`: no prime exists below n. Use n greater than 2.
- **Example:**

```text
=SEQUENCES.PREV_PRIME(100)
```

Printed result (one line for each cell, top to bottom):

```text
97
```

- **Method:** It tests n-1, n-2 and so on down until it finds a prime.

### `primes_into`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

- **Call:** `=SEQUENCES.PRIMES_INTO(out)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | cell or number | none (dimensionless) | the buffer length | Integer prime count, 0 through 16777216. |

- **Result:** A column of numbers or exact digit text. The first out primes, starting at 2. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
- **Example:**

```text
=SEQUENCES.PRIMES_INTO(8)
```

Printed result (one line for each cell, top to bottom):

```text
2
3
5
7
11
13
17
19
```

- **Method:** It walks the primes in order with a prime test.

### `pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

- **Call:** `=SEQUENCES.PYRAMIDAL(s, n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | cell or number | none (dimensionless) | the number of sides | Integer side count, 3 through 4294967295. |
| `n` | cell or number | none (dimensionless) | the number of polygonal layers | Integer index or count, 0 through 2^64 - 1; largest Excel input 2^64 - 2048. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The s-gonal pyramidal number. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use s at least 3.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.PYRAMIDAL(3, 4)
```

Printed result (one line for each cell, top to bottom):

```text
20
```

- **Method:** It sums the polygon layers with an exact formula.

### `stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

- **Call:** `=SEQUENCES.STIRLING1(n, k)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the number of items | Integer element count, 0 through 65535. |
| `k` | cell or number | none (dimensionless) | the number of cycles | Integer index or count, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unsigned Stirling number of the first kind c(n, k). The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n at most 65535.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.STIRLING1(5, 2)
```

Printed result (one line for each cell, top to bottom):

```text
50
```

- **Method:** It updates a narrow band of values with an exact sum for each cycle.

### `stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

- **Call:** `=SEQUENCES.STIRLING2(n, k)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the number of items | Integer element count, 0 through 65535. |
| `k` | cell or number | none (dimensionless) | the number of nonempty groups | Integer index or count, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The Stirling number of the second kind S(n, k). The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n at most 65535.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.STIRLING2(5, 2)
```

Printed result (one line for each cell, top to bottom):

```text
15
```

- **Method:** It updates a narrow band of values with an exact sum for each group.

### `subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

- **Call:** `=SEQUENCES.SUBFACTORIAL(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the number of items to arrange with none in its starting place | Integer index or count, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The subfactorial !n. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the unsigned 64-bit type. Use fewer terms or smaller values.
- **Example:**

```text
=SEQUENCES.SUBFACTORIAL(5)
```

Printed result (one line for each cell, top to bottom):

```text
44
```

- **Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

### `totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

- **Call:** `=SEQUENCES.TOTIENT(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index or the number to test | Integer count, 1 through 2^64 - 1 (largest Excel input 2^64 - 2048). |

- **Result:** One number, or exact digit text for a magnitude above 2^53. Euler's totient of n. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table. Use n greater than zero.
- **Example:**

```text
=SEQUENCES.TOTIENT(36)
```

Printed result (one line for each cell, top to bottom):

```text
12
```

- **Method:** It splits n into prime factors and applies the product formula.

### `motzkin`

**In plain words:** Tells you how many Motzkin paths of length n there are: paths with steps up, level and down that stay at or above the start and end there. The sequence starts 1, 1, 2, 4, 9, 21. The u64 result fits up to n = 45.

- **Call:** `=SEQUENCES.MOTZKIN(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index | Integer index, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the output type. Use a smaller n.
- **Example:**

```text
=SEQUENCES.MOTZKIN(9)
```

Printed result (one line for each cell, top to bottom):

```text
835
```

- **Method:** It sums C(n, 2k) times the Catalan number of k, with checked integer steps.

### `motzkin_u128`

**In plain words:** Same as MOTZKIN, but the result may use up to 128 bits. The u128 result fits up to n = 86.

- **Call:** `=SEQUENCES.MOTZKIN_U128(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index | Integer index, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the output type. Use a smaller n.
- **Example:**

```text
=SEQUENCES.MOTZKIN_U128(60)
```

Printed result (one line for each cell, top to bottom):

```text
128453535912993825479057919
```

- **Method:** It sums C(n, 2k) times the Catalan number of k, with checked integer steps.

### `schroeder_large`

**In plain words:** Tells you the large Schroeder number: lattice paths from (0,0) to (n,n) with east, north and diagonal steps that stay on or below the diagonal. The sequence starts 1, 2, 6, 22, 90. The u64 result fits up to n = 28.

- **Call:** `=SEQUENCES.SCHROEDER_LARGE(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index | Integer index, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the output type. Use a smaller n.
- **Example:**

```text
=SEQUENCES.SCHROEDER_LARGE(3)
```

Printed result (one line for each cell, top to bottom):

```text
22
```

- **Method:** It sums C(n + k, 2k) times the Catalan number of k, with checked integer steps.

### `schroeder_large_u128`

**In plain words:** Same as SCHROEDER_LARGE, but the result may use up to 128 bits. The u128 result fits up to n = 53.

- **Call:** `=SEQUENCES.SCHROEDER_LARGE_U128(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index | Integer index, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the output type. Use a smaller n.
- **Example:**

```text
=SEQUENCES.SCHROEDER_LARGE_U128(40)
```

Printed result (one line for each cell, top to bottom):

```text
13033522069997514889215092274
```

- **Method:** It sums C(n + k, 2k) times the Catalan number of k, with checked integer steps.

### `schroeder_small`

**In plain words:** Tells you the small Schroeder number: half of the large one for n at least 1, and 1 for n = 0. The sequence starts 1, 1, 3, 11, 45. The u64 result fits up to n = 28.

- **Call:** `=SEQUENCES.SCHROEDER_SMALL(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index | Integer index, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the output type. Use a smaller n.
- **Example:**

```text
=SEQUENCES.SCHROEDER_SMALL(3)
```

Printed result (one line for each cell, top to bottom):

```text
11
```

- **Method:** It halves the exact sum of the large Schroeder number.

### `schroeder_small_u128`

**In plain words:** Same as SCHROEDER_SMALL, but the result may use up to 128 bits. The u128 result fits up to n = 54.

- **Call:** `=SEQUENCES.SCHROEDER_SMALL_U128(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index | Integer index, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the output type. Use a smaller n.
- **Example:**

```text
=SEQUENCES.SCHROEDER_SMALL_U128(40)
```

Printed result (one line for each cell, top to bottom):

```text
6516761034998757444607546137
```

- **Method:** It halves the exact sum of the large Schroeder number.

### `zigzag`

**In plain words:** Tells you the Euler zigzag number: the count of alternating permutations. The sequence starts 1, 1, 1, 2, 5, 16, 61. The u64 result fits up to n = 24.

- **Call:** `=SEQUENCES.ZIGZAG(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index | Integer index, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the output type. Use a smaller n.
- **Example:**

```text
=SEQUENCES.ZIGZAG(5)
```

Printed result (one line for each cell, top to bottom):

```text
16
```

- **Method:** It builds the Seidel triangle row by row. The add-in sizes the work memory for you.

### `zigzag_u128`

**In plain words:** Same as ZIGZAG, but the result may use up to 128 bits. The u128 result fits up to n = 38.

- **Call:** `=SEQUENCES.ZIGZAG_U128(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index | Integer index, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the output type. Use a smaller n.
- **Example:**

```text
=SEQUENCES.ZIGZAG_U128(30)
```

Printed result (one line for each cell, top to bottom):

```text
441543893249023104553682821
```

- **Method:** It builds the Seidel triangle row by row. The add-in sizes the work memory for you.

### `zigzag_work_len`

**In plain words:** Tells you how many work entries a zigzag call for index n needs: 2 (n + 1). The other functions use it for you. It exists so that every function of the wasm module has an Excel name.

- **Call:** `=SEQUENCES.ZIGZAG_WORK_LEN(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index | Integer index, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
- **Example:**

```text
=SEQUENCES.ZIGZAG_WORK_LEN(5)
```

Printed result (one line for each cell, top to bottom):

```text
12
```

- **Method:** It returns 2 (n + 1).

### `bernoulli`

**In plain words:** Tells you the Bernoulli number B(n) as a reduced fraction. B(1) is -1/2. Odd n of 3 or more give 0/1. The i128 result fits up to n = 38.

- **Call:** `=SEQUENCES.BERNOULLI(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index | Integer index, 0 through 4294967295. |

- **Result:** Two numbers in one row: the numerator, then the denominator (both exact digit text above 2^53). The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the output type. Use a smaller n.
- **Example:**

```text
=SEQUENCES.BERNOULLI(16)
```

Printed result (one line for each cell, top to bottom):

```text
-3617
510
```

- **Method:** For even n it divides n times the zigzag number of n - 1 by 2^n (2^n - 1) and reduces the fraction with a gcd.

### `genocchi`

**In plain words:** Tells you the Genocchi number G(n) = 2 (1 - 2^n) B(n). G(0) is 0 and G(1) is 1. The i128 result fits up to n = 38.

- **Call:** `=SEQUENCES.GENOCCHI(n)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell or number | none (dimensionless) | the index | Integer index, 0 through 4294967295. |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the output type. Use a smaller n.
- **Example:**

```text
=SEQUENCES.GENOCCHI(8)
```

Printed result (one line for each cell, top to bottom):

```text
17
```

- **Method:** For even n it divides n times the zigzag number of n - 1 by 2^(n - 1), an exact division.

### `prime_count_work_len`

**In plain words:** Tells you how many work entries PRIME_COUNT needs for x: 2 (floor(sqrt(x)) + 1). PRIME_COUNT uses it for you.

- **Call:** `=SEQUENCES.PRIME_COUNT_WORK_LEN(x)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | cell or number | none (dimensionless) | the upper bound | Integer value, 0 through 70000000000000 (the work memory has at most 16777216 entries). |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
- **Example:**

```text
=SEQUENCES.PRIME_COUNT_WORK_LEN(100)
```

Printed result (one line for each cell, top to bottom):

```text
22
```

- **Method:** It returns 2 (floor(sqrt(x)) + 1).

### `prime_count`

**In plain words:** Tells you how many primes are at most x.

- **Call:** `=SEQUENCES.PRIME_COUNT(x)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | cell or number | none (dimensionless) | the upper bound | Integer value, 0 through 70000000000000 (the work memory has at most 16777216 entries). |

- **Result:** One number, or exact digit text for a magnitude above 2^53. The unit is none (dimensionless).
- **Errors:**
  - `#NUM!`: an input has the wrong type, size or value. Correct it to match the Inputs table.
  - `#VALUE!`: a result or checked intermediate value does not fit the output type. Use a smaller x.
- **Example:**

```text
=SEQUENCES.PRIME_COUNT(100)
```

Printed result (one line for each cell, top to bottom):

```text
25
```

- **Method:** It counts with Lucy's sieve over the values floor(x / i), in work memory that the add-in sizes for you.

## Errors

| Condition | Excel cell |
|---|---|
| Invalid input, including noninteger, nonfinite, out-of-range inputs and short buffers | `#NUM!` |
| No value: absent membership, no inferred recurrence, or previous prime at n <= 2 | `#NUM!` |
| Integer overflow, including a checked intermediate overflow | `#VALUE!` |
| Wrapper bad call or a reported panic status | `#VALUE!` |

The hover message is `input: reason`, for example `n: integer out of range` for
`=SEQUENCES.TOTIENT(0)`. When the reason is empty, the error kind is used instead,
for example `x: no_value` for absent membership. The runtime creates an Office
`CustomFunctions.Error` with that message. The Node example shows the cell code
and message together. `#N/A` is supported by the error factory but no current
sequence error maps to it. Unrelated JavaScript errors and wasm traps are rethrown;
they are not converted into sequence errors.

## Number types

Excel uses double precision numbers. Enter formulas as `=SEQUENCES.FIBONACCI(10)`. All arguments and results are
**dimensionless**: indices, counts, terms, coefficients, residues, or buffer lengths.
The table lists arguments in formula order and the Rust function behind each Excel id.

Excel numeric inputs are double precision only (IEEE 754 binary64); there is no
single precision variant. Inputs must be finite integers within their stated range.
Excel may round an integer before the add-in receives it, especially above 2^53.
The add-in computes with the integer represented by that double, so it cannot recover
lost input digits. Text inputs are not an arbitrary-precision input interface.

Scalar results and spilled column entries are numbers through magnitude 2^53;
integers with larger magnitudes are returned as exact decimal digit text. This keeps
result digits, but converting that text back to an Excel number can lose precision.
Primality returns `TRUE` or `FALSE`. Results and checked intermediate operations
must fit the Rust binding's integer type; unsigned sequence results use u64, signed
transforms and exact recurrences use i128. See [the wasm guide](https://github.com/ricemath/ricemath-sequences/blob/main/docs/wasm.md) for the ABI.

In the table, u32 spans 0 through 4294967295. The largest Excel double in the u64
input domain is 2^64 - 2048, and in the u128 domain it is 2^128 - 2^75. For i128
ranges, Excel inputs span -2^127 through 2^127 - 2^74. These are representable
endpoints, not a promise that every intervening integer can be expressed in Excel.

Range arguments are flattened row by row. `N` means the flattened input length;
`L` is the recurrence order (coefficient count). `out` and `work` are numeric buffer
lengths, not worksheet ranges; each is an integer from 0 through 16777216, with
additional minimums below. The wrapper also limits total encoded argument slots.
Array functions return a single column to spill into empty cells. Prefixes start
at index zero except primes (which start at 2); Euler and Moebius transforms use
one-based terms, while binomial transforms use zero-based terms.

## Accuracy

The core results are exact whole numbers. Tests compare them with independent exact reference values. They allow no tolerance. The Office add-in returns exact digit text when the magnitude exceeds 2^53. Its largest result error is 0. Input rounding can change the problem before the call. The XLL converts results to double, so a large result can round.

Not in this language yet: `is_prime_u128`, `factor`, `factor_u128`, `radical`, `abc_quality`. The add-in calls the WebAssembly module, which calls the C library, and the C library does not have these five functions yet. They follow in the task for `capi/`.

## Release notes

Newest first. The add-ins have no registry release yet.

- **Unreleased:** the 38 sequence functions in the `SEQUENCES` namespace, as an Office add-in and as an XLL. Build them from a checkout.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-sequences/issues). The XLL install and technical text is in [the XLL page](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel-xll.md).


## Technical notes

The Office.js add-in exposes all 38 sequence functions in the `SEQUENCES` namespace.
Nothing is published to AppSource or npm. The native XLL chain follows this Office.js
chain; it is a separate binding, not a requirement for this add-in.

### Function reference table


| Excel name (id) | Arguments, units and ranges (all dimensionless) | Rust function |
|---|---|---|
| `SEQUENCES.TOTIENT` | `n`: Integer count, 1 through u64::MAX (largest Excel input 2^64 - 2048). | `arithmetic::totient` |
| `SEQUENCES.MOBIUS` | `n`: Integer count, 1 through u64::MAX (largest Excel input 2^64 - 2048). | `arithmetic::mobius` |
| `SEQUENCES.DIVISOR_COUNT` | `n`: Integer count, 1 through u64::MAX (largest Excel input 2^64 - 2048). | `arithmetic::divisor_count` |
| `SEQUENCES.DIVISOR_SIGMA` | `k`: Dimensionless integer exponent, 0 through u32::MAX (4294967295).; `n`: Integer count, 1 through u64::MAX (largest Excel input 2^64 - 2048). | `arithmetic::divisor_sigma` |
| `SEQUENCES.OMEGA` | `n`: Integer count, 1 through u64::MAX; largest Excel input 2^64 - 2048. | `arithmetic::omega` |
| `SEQUENCES.BIG_OMEGA` | `n`: Integer count, 1 through u64::MAX; largest Excel input 2^64 - 2048. | `arithmetic::big_omega` |
| `SEQUENCES.BINOMIAL` | `n`: Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048.; `k`: Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `combinatorial::binomial` |
| `SEQUENCES.CATALAN` | `n`: Integer index or count, 0 through u32::MAX (4294967295). | `combinatorial::catalan` |
| `SEQUENCES.BELL` | `n`: Integer index or count, 0 through u32::MAX (4294967295). | `combinatorial::bell` |
| `SEQUENCES.STIRLING2` | `n`: Integer element count, 0 through 65535.; `k`: Integer index or count, 0 through u32::MAX (4294967295). | `combinatorial::stirling2` |
| `SEQUENCES.STIRLING1` | `n`: Integer element count, 0 through 65535.; `k`: Integer index or count, 0 through u32::MAX (4294967295). | `combinatorial::stirling1` |
| `SEQUENCES.FACTORIAL` | `n`: Integer index or count, 0 through u32::MAX (4294967295). | `elementary::factorial` |
| `SEQUENCES.DOUBLE_FACTORIAL` | `n`: Integer index or count, 0 through u32::MAX (4294967295). | `elementary::double_factorial` |
| `SEQUENCES.SUBFACTORIAL` | `n`: Integer index or count, 0 through u32::MAX (4294967295). | `elementary::subfactorial` |
| `SEQUENCES.POLYGONAL` | `s`: Integer side count, 3 through u32::MAX (4294967295).; `n`: Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `elementary::polygonal` |
| `SEQUENCES.PYRAMIDAL` | `s`: Integer side count, 3 through u32::MAX (4294967295).; `n`: Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `elementary::pyramidal` |
| `SEQUENCES.FIBONACCI` | `n`: Integer index or count, 0 through u32::MAX (4294967295). | `fibonacci::fibonacci` |
| `SEQUENCES.POLYGONAL_INDEX` | `s`: Integer side count, 3 through u32::MAX (4294967295).; `x`: Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `elementary::polygonal_index` |
| `SEQUENCES.BERLEKAMP_MASSEY` | `seq`: Integer residue range, row by row; each value from 0 through p - 1.; `p`: Integer prime, 2 through u64::MAX; largest Excel input 2^64 - 2048.; `out`: Integer buffer length, at least the number N of residues, at most 16777216.; `work`: Integer scratch length, at least 2 N + 2, at most 16777216. | `berlekamp_massey::berlekamp_massey` |
| `SEQUENCES.EULER_TRANSFORM` | `a`: Integer range in i128, row by row, indexed from one.; `out`: Integer output length, at least the input length, at most 16777216.; `work`: Integer scratch length, at least the input length, at most 16777216. | `euler_transform::euler_transform` |
| `SEQUENCES.INVERSE_EULER_TRANSFORM` | `b`: Integer range in i128, row by row, indexed from one.; `out`: Integer output length, at least the input length, at most 16777216.; `work`: Integer scratch length, at least the input length, at most 16777216. | `euler_transform::inverse_euler_transform` |
| `SEQUENCES.LUCAS` | `n`: Integer index, 0 through u32::MAX (4294967295). | `fibonacci::lucas` |
| `SEQUENCES.FIBONACCI_INTO` | `out`: Integer term count, 0 through 16777216; u64 holds at most 94 terms. | `fibonacci::fibonacci_into` |
| `SEQUENCES.FIBONACCI_INDEX` | `x`: Integer value, 0 through u128::MAX; largest Excel input 2^128 - 2^75. | `fibonacci::fibonacci_index` |
| `SEQUENCES.GUESS_LINEAR_RECURRENCE` | `seq`: Integer range in i128, row by row.; `out`: Integer coefficient buffer length, at least N terms, at most 16777216.; `work`: Integer scratch length, at least 5 N + 2, at most 16777216. | `guess::guess_linear_recurrence` |
| `SEQUENCES.LINEAR_RECURRENCE_NTH` | `coeffs`: Nonempty integer coefficient range in i128, row by row, length L.; `init`: Integer initial term range in i128, row by row, exactly L terms.; `n`: Integer index, 0 through u64::MAX; largest Excel input 2^64 - 2048.; `work`: Integer scratch length, at least L, at most 16777216. | `linear_recurrence::linear_recurrence_nth` |
| `SEQUENCES.LINEAR_RECURRENCE_NTH_MOD` | `coeffs`: Nonempty integer residue range, row by row, 0 through p - 1, length L.; `init`: Integer residue range, row by row, 0 through p - 1, exactly L terms.; `n`: Integer index, 0 through u64::MAX; largest Excel input 2^64 - 2048.; `p`: Integer modulus, 2 through u64::MAX; largest Excel input 2^64 - 2048.; `work`: Integer scratch length, at least 4 L, at most 16777216. | `linear_recurrence::linear_recurrence_nth_mod` |
| `SEQUENCES.PARTITIONS_INTO` | `out`: Integer term count, 0 through 16777216; u64 holds at most 417 terms. | `partitions::partitions_into` |
| `SEQUENCES.DISTINCT_PARTITIONS_INTO` | `out`: Integer term count, 0 through 16777216; u64 holds at most 792 terms. | `partitions::distinct_partitions_into` |
| `SEQUENCES.IS_PRIME` | `n`: Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `primes::is_prime` |
| `SEQUENCES.NEXT_PRIME` | `n`: Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `primes::next_prime` |
| `SEQUENCES.PREV_PRIME` | `n`: Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `primes::prev_prime` |
| `SEQUENCES.PRIMES_INTO` | `out`: Integer prime count, 0 through 16777216. | `primes::primes_into` |
| `SEQUENCES.NTH_PRIME` | `n`: Integer index, 1 through u32::MAX (4294967295). | `primes::nth_prime` |
| `SEQUENCES.MOTZKIN` | `n`: Integer index, 0 through 4294967295. | `combinatorial::motzkin` |
| `SEQUENCES.MOTZKIN_U128` | `n`: Integer index, 0 through 4294967295. | `combinatorial::motzkin` |
| `SEQUENCES.SCHROEDER_LARGE` | `n`: Integer index, 0 through 4294967295. | `combinatorial::schroeder_large` |
| `SEQUENCES.SCHROEDER_LARGE_U128` | `n`: Integer index, 0 through 4294967295. | `combinatorial::schroeder_large` |
| `SEQUENCES.SCHROEDER_SMALL` | `n`: Integer index, 0 through 4294967295. | `combinatorial::schroeder_small` |
| `SEQUENCES.SCHROEDER_SMALL_U128` | `n`: Integer index, 0 through 4294967295. | `combinatorial::schroeder_small` |
| `SEQUENCES.ZIGZAG` | `n`: Integer index, 0 through 4294967295. | `combinatorial::zigzag` |
| `SEQUENCES.ZIGZAG_U128` | `n`: Integer index, 0 through 4294967295. | `combinatorial::zigzag` |
| `SEQUENCES.ZIGZAG_WORK_LEN` | `n`: Integer index, 0 through 4294967295. | `combinatorial::zigzag_work_len` |
| `SEQUENCES.BERNOULLI` | `n`: Integer index, 0 through 4294967295. | `combinatorial::bernoulli` |
| `SEQUENCES.GENOCCHI` | `n`: Integer index, 0 through 4294967295. | `combinatorial::genocchi` |
| `SEQUENCES.PRIME_COUNT_WORK_LEN` | `x`: Integer value, 0 through 70000000000000 (the work memory has at most 16777216 entries). | `primes::prime_count_work_len` |
| `SEQUENCES.PRIME_COUNT` | `x`: Integer value, 0 through 70000000000000 (the work memory has at most 16777216 entries). | `primes::prime_count` |
| `SEQUENCES.BINOMIAL_TRANSFORM` | `a`: Integer range in i128, row by row, at most 128 terms.; `out`: Integer output length, at least the input length, at most 16777216. | `transform::binomial_transform` |
| `SEQUENCES.INVERSE_BINOMIAL_TRANSFORM` | `a`: Integer range in i128, row by row, at most 128 terms.; `out`: Integer output length, at least the input length, at most 16777216. | `transform::inverse_binomial_transform` |
| `SEQUENCES.MOBIUS_TRANSFORM` | `a`: Integer range in i128, row by row, indexed from one.; `out`: Integer output length, at least the input length, at most 16777216. | `transform::mobius_transform` |
| `SEQUENCES.INVERSE_MOBIUS_TRANSFORM` | `a`: Integer range in i128, row by row, indexed from one.; `out`: Integer output length, at least the input length, at most 16777216. | `transform::inverse_mobius_transform` |

For `BERLEKAMP_MASSEY`, residues must be below the prime `p`. For
`LINEAR_RECURRENCE_NTH_MOD`, residues must be below `p`, which need not be prime.
`STIRLING1` and `STIRLING2` require n <= 65535 even though their JavaScript adapter
accepts u32 before the Rust domain check. Binomial coefficients with k > n are zero.
A valid input range does not guarantee a result fits: for example, `FACTORIAL(21)`
overwhelms u64 and produces `#VALUE!`.

### How it works

The manifest declares namespace `SEQUENCES` and a long-lived shared runtime page,
`excel/src/functions.html`. That page loads Office.js and `register.js`. After
`Office.onReady`, registration fetches the local wasm module, calls `load`, installs
it with `setEngine`, sets the Office error factory, and associates every id with
its function adapter. One loaded instance serves synchronous calls in that runtime.

`excel/generated/functions.json` is generated from the JSDoc in
`excel/src/functions.ts` by `excel/tools/addin.mjs functions-json`. It supplies
Excel's names, descriptions, parameter shapes and result shapes. The check mode
compares it with the source; do not edit generated metadata by hand.

The adapters convert Excel doubles and row-major ranges into exact wrapper integers
and convert results back into numbers or digit text. `wasm/js/sequences.js` marshals
the numbered ABI of the Rust `wasm/` crate, which uses the C boundary and the core
sequence functions. There is no npm runtime dependency. The built directory includes
the compiled adapters, wrapper, wasm binary, page, metadata and manifest.

### Lint and tests

The owner installs host tooling outside this private package; no `npm install`
runs in the gate:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host prefix. Run `nice -n 10 tools/gate.sh`
from the checkout. A successful run ends with `GATE GREEN`. Its Excel steps are:

- Compare generated `functions.json` with the JSDoc.
- Run strict `tsc --noEmit` on source and tests, with erasable syntax, NodeNext,
  rewritten relative import extensions, and unchecked indexed access checking.
  The documentation test imports the example's formatter, so it is checked too.
- Scan lint exceptions; run ESLint with typescript-eslint strict checks on source
  and tests and Prettier on all of `excel/`.
- Check the manifest locally.
- Run every `excel/tests/*.test.ts` under Node with `--experimental-strip-types`,
  using `RICEMATH_SEQUENCES_WASM` and native `RICEMATH_SEQUENCES_RESULTS` from the gate.
- Build the add-in into `target/excel/dist`.

Exceptions, when needed, use only
`// eslint-disable-next-line <rule> -- <reason>`. This example needs none.
The Node tests need no Excel installation: they check dispatch, input boundaries,
errors, spilled range order, generated metadata, registration and build output.
Fixture replay compares all bound native rows by exact bits or mapped errors;
inputs that Excel cannot express exactly are checked through an injected wrapper.
The Rust tests separately validate the values against generated exact fixtures.

`excel/tests/user-page.test.ts` extracts all 40 cell examples and replays them through the binding.
`excel/tests/docs.test.ts` checks every function id, the required guide sections,
the README link, the exact example source and every output line. A deliberate
in-memory change to an output line must fail with a `docs/excel.md:<line>` diagnostic.
To run only those documentation checks after building the wasm module:

```sh
RICEMATH_SEQUENCES_WASM="$PWD/target/wasm/ricemath_sequences_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

### Example

Run [the example](https://github.com/ricemath/ricemath-sequences/blob/main/excel/examples/example.ts) from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_sequences_wasm.wasm
```

Its first argument is the module path. It uses the same adapters as Excel, with
five formulas from different modules and two error cells. Numeric cells are
printed with 12 significant digits; exact digit-text cells retain all their digits.
Excel's number format may display fewer digits. Error messages shown beside the
codes are the hover messages, not extra worksheet cells.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell (12 significant digits; errors include hover message)
=SEQUENCES.FIBONACCI(10) | 55.0000000000
=SEQUENCES.BINOMIAL(10,3) | 120.000000000
=SEQUENCES.FACTORIAL(6) | 720.000000000
=SEQUENCES.TOTIENT(36) | 12.0000000000
=SEQUENCES.NEXT_PRIME(100) | 101.000000000
=SEQUENCES.TOTIENT(0) | #NUM!: n: integer out of range
=SEQUENCES.DIVISOR_SIGMA(128,2) | #VALUE!: : the divisor sum does not fit the output type
```

```ts
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/sequences.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export function display(value: number | string | boolean): string {
  if (typeof value === "number") return value.toPrecision(12);
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  return value;
}

function cell(fn: () => number | string): string {
  try {
    return display(fn());
  } catch (error: unknown) {
    if (error instanceof Error && /^#(?:NUM!|VALUE!):/u.test(error.message)) {
      return error.message;
    }
    throw error;
  }
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path)
    throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts module.wasm");
  setEngine(await load(await readFile(path)));
  const rows: readonly (readonly [string, () => number | string])[] = [
    ["=SEQUENCES.FIBONACCI(10)", (): number | string => functions.fibonacci(10)],
    ["=SEQUENCES.BINOMIAL(10,3)", (): number | string => functions.binomial(10, 3)],
    ["=SEQUENCES.FACTORIAL(6)", (): number | string => functions.factorial(6)],
    ["=SEQUENCES.TOTIENT(36)", (): number | string => functions.totient(36)],
    ["=SEQUENCES.NEXT_PRIME(100)", (): number | string => functions.next_prime(100)],
    ["=SEQUENCES.TOTIENT(0)", (): number | string => functions.totient(0)],
    ["=SEQUENCES.DIVISOR_SIGMA(128,2)", (): number | string => functions.divisor_sigma(128, 2)],
  ];
  console.log("Formula | Cell (12 significant digits; errors include hover message)");
  for (const [formula, fn] of rows) console.log(`${formula} | ${cell(fn)}`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main();
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
