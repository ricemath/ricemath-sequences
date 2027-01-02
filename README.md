# ricemath-sequences

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sequences/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sequences/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sequences/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sequences/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-sequences/blob/main/blood/README.md)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type that you chose, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

Students, teachers, programmers and puzzle fans use it. Anyone who needs exact counting numbers can use it.

Example: `binomial(12, 5)` gives 792. This is the number of ways to pick 5 players from 12.

This crate is the Rust version of the library.
It supports `no_std`, does not allocate memory, has no unsafe code and has no dependencies.
All inputs and outputs are dimensionless integers. There is no `f32` or `f64` API.

### Words to know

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

## Install

Run this command in your project:

```sh
cargo add ricemath-sequences
```

As an alternative, add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-sequences = "0.1"
```

Supported versions and platforms:

- Rust 1.85 or newer, edition 2024.
- Any platform that Rust supports. The crate has no platform code and no dependency.
- For `no_std`, set `default-features = false` on the dependency.

Import the crate as `ricemath_sequences`:

```rust,ignore
use ricemath_sequences::{Error, fibonacci};
```

The crate is on crates.io as `ricemath-sequences`. Releases: 0.1.0 and 0.1.1, both on 2026-12-08, and 0.1.2 on 2026-12-14.

### Use another language

- Python: PyPI `pyrmathsequences`, release 0.1.1 (2026-12-11). See [the Python page](https://github.com/ricemath/ricemath-sequences/blob/main/docs/python.md).
- JavaScript and TypeScript: npm `@ricemath/sequences`, release 0.1.1 (2026-12-12). See [the JavaScript page](https://github.com/ricemath/ricemath-sequences/blob/main/docs/wasm.md).
- Go: install with `go get ricemath.com/sequences@v0.1.2`, or build it from a checkout, as [the Go page](https://github.com/ricemath/ricemath-sequences/blob/main/docs/go.md) shows.
- Ada: install with `alr with ricemath_sequences`. If the registry does not have this version, build it from a copy of this repository, as [the Ada page](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) shows.
- Perl: install with `cpanm Math::RiceMath::Sequences`, or build it from this checkout. See [the Perl page](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md).
- C: on a compiler without 128-bit integers, such as the Microsoft compiler `cl`, eighteen functions are not declared; the rest work. GCC, Clang and clang-cl have them all. See [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md#compilers-and-128-bit-integers) for the list.
- C, MATLAB and Octave, and Excel: build them from a checkout. See [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md), [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md), [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) and [Excel (XLL)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel-xll.md).

See [worked examples](docs/pages/examples.md) for counting teams, cycle offsets and a weekly estimate.

## Quick start

This complete program gets a result. The block after it shows the printed result.

```rust
use ricemath_sequences::binomial;

fn main() {
    println!("{:?}", binomial::<u64>(12, 5));
}
```

```text
Ok(792)
```

This complete program shows an error. The Fibonacci term at index 94 does not fit in `u64`.

```rust
use ricemath_sequences::fibonacci;

fn main() {
    println!("{:?}", fibonacci::<u64>(94));
}
```

```text
Err(Overflow { reason: "the term does not fit the output type" })
```

This function body fills a prefix, which is the start of a sequence, and checks each term. Use `?` to pass an error to the caller. The function returns `Result<(), Error>`.

```rust
use ricemath_sequences::{Error, fibonacci, fibonacci_into};

let mut terms = [0_u64; 12];
fibonacci_into(&mut terms)?;
for (n, term) in (0_u32..).zip(terms) {
    assert_eq!(fibonacci::<u64>(n)?, term);
}
assert!(matches!(fibonacci::<u64>(94), Err(Error::Overflow { .. })));
assert!(fibonacci::<u128>(94).is_ok());
Ok::<(), Error>(())
```

```text
Ok(())
```

The tests extract, compile and run each example. They compare its output with the printed result. See [tests/doc_examples.rs](https://github.com/ricemath/ricemath-sequences/blob/main/tests/doc_examples.rs).

## Functions

The short examples below are function bodies. Each returns the displayed value. Use `println!("{:?}", value)` to print that value with Rust's `Debug` format. `Ok(value)` means success. `Err(error)` means failure. `Some(value)` means a value exists. `None` means no value exists.

Each task has a guide page. The [guide index](https://github.com/ricemath/ricemath-sequences/blob/main/docs/guide/index.md) shows which function you need.

- [Fibonacci and Lucas numbers, prefixes and membership](https://github.com/ricemath/ricemath-sequences/blob/main/docs/guide/fibonacci-and-lucas-numbers.md)
- [Combinations, Catalan objects, set partitions and Stirling numbers](https://github.com/ricemath/ricemath-sequences/blob/main/docs/guide/binomial-catalan-bell-and-stirling-numbers.md)
- [Factorials, derangements, polygonal and pyramidal numbers](https://github.com/ricemath/ricemath-sequences/blob/main/docs/guide/factorials-and-figurate-numbers.md)
- [Integer partitions and partitions into distinct parts](https://github.com/ricemath/ricemath-sequences/blob/main/docs/guide/integer-partition-numbers.md)
- [Primality tests and the next, previous or nth prime](https://github.com/ricemath/ricemath-sequences/blob/main/docs/guide/test-primality-and-find-primes.md)
- [Euler's totient, Moebius (Möbius) function, divisors and prime-factor counts](https://github.com/ricemath/ricemath-sequences/blob/main/docs/guide/totient-mobius-and-divisor-functions.md)
- [Binomial, Moebius and Euler transforms and their inverses](https://github.com/ricemath/ricemath-sequences/blob/main/docs/guide/binomial-mobius-and-euler-transforms.md)
- [Linear recurrences with Berlekamp-Massey, and recurrence terms](https://github.com/ricemath/ricemath-sequences/blob/main/docs/guide/find-and-evaluate-linear-recurrences.md)

A `-` in the OEIS column means that the module documentation names no A-number. The A-numbers were not checked against the OEIS. The `divisor_sigma` A-number is for `k = 1`.

- [`fibonacci`](#fibonacci): returns Fibonacci term F(n), `T`; inputs Index n, `u32`. OEIS A000045.
- [`lucas`](#lucas): returns Lucas term L(n), `T`; inputs Index n, `u32`. OEIS A000032.
- [`fibonacci_into`](#fibonacci_into): returns Fibonacci prefix in `out: &mut [T]`; inputs Output length, a term count. OEIS A000045.
- [`fibonacci_index`](#fibonacci_index): returns Smallest matching index, `Option<u32>`; inputs Candidate term x, `u128`. OEIS A000045.
- [`binomial`](#binomial): returns Binomial coefficient C(n,k), `T`; inputs Counts n and k, `u64`. OEIS A007318.
- [`catalan`](#catalan): returns Catalan number C(n), `T`; inputs Index n, `u32`. OEIS A000108.
- [`bell`](#bell): returns Number of set partitions, `T`; inputs Set size n, `u32`. OEIS A000110.
- [`stirling2`](#stirling2): returns Partitions into k nonempty sets, `T`; inputs Counts n and k, `u32`. OEIS A008277.
- [`stirling1`](#stirling1): returns Permutations with k cycles, `T`; inputs Counts n and k, `u32`. OEIS A008275 (signed; this function gives absolute values).
- [`factorial`](#factorial): returns Factorial n!, `T`; inputs Count n, `u32`. OEIS A000142.
- [`double_factorial`](#double_factorial): returns Double factorial n!!, `T`; inputs Count n, `u32`. OEIS A006882.
- [`subfactorial`](#subfactorial): returns Derangement count !n, `T`; inputs Count n, `u32`. OEIS A000166.
- [`polygonal`](#polygonal): returns Polygonal term P(s,n), `T`; inputs Sides s, `u32`; index n, `u64`.
- [`pyramidal`](#pyramidal): returns Sum of P(s,i) through n, `T`; inputs Sides s, `u32`; index n, `u64`.
- [`polygonal_index`](#polygonal_index): returns Matching index, `Option<u64>`; inputs Sides s, `u32`; candidate x, `u64`.
- [`partitions_into`](#partitions_into): returns Partition counts p(n) in `out: &mut [T]`; inputs Output length, a term count. OEIS A000041.
- [`distinct_partitions_into`](#distinct_partitions_into): returns Distinct-part counts q(n) in `out: &mut [T]`; inputs Output length, a term count. OEIS A000009.
- [`is_prime`](#is_prime): returns Primality, `bool`; inputs Candidate n, `u64`. OEIS A000040.
- [`next_prime`](#next_prime): returns Smallest prime strictly above n, `u64`; inputs Lower bound n, `u64`. OEIS A000040.
- [`prev_prime`](#prev_prime): returns Largest prime strictly below n, `u64`; inputs Upper bound n, `u64`. OEIS A000040.
- [`primes_into`](#primes_into): returns First primes in `out: &mut [u64]`; inputs Output length, a prime count. OEIS A000040.
- [`nth_prime`](#nth_prime): returns nth prime, `u64`; inputs One-based index n, `u32`. OEIS A000040.
- [`is_prime_u128`](#is_prime_u128): tests a number to 128 bits, `PrimeTest`; inputs Number to test, `u128`.
- [`factor`](#factor): prime factors with exponents, count; inputs Number n, `u64`, and an output slice.
- [`factor_u128`](#factor_u128): prime factors within a step limit, `Factored`; inputs Number n, `u128`, step limit, output slice.
- [`radical`](#radical): product of the different primes, `u64`; inputs Number n, `u64`.
- [`abc_quality`](#abc_quality): quality of a + b = c, `f64`; inputs a, b, c, `u64`.
- [`totient`](#totient): returns Euler totient phi(n), `u64`; inputs Positive integer n, `u64`. OEIS A000010.
- [`mobius`](#mobius): returns Moebius value mu(n), `i8`; inputs Positive integer n, `u64`. OEIS A008683.
- [`divisor_count`](#divisor_count): returns Number of positive divisors, `u64`; inputs Positive integer n, `u64`. OEIS A000005.
- [`divisor_sigma`](#divisor_sigma): returns Sum of kth powers of divisors, `T`; inputs Exponent k, `u32`; positive n, `u64`. OEIS A000203.
- [`omega`](#omega): returns Distinct prime-factor count, `u32`; inputs Positive integer n, `u64`. OEIS A001221.
- [`big_omega`](#big_omega): returns Prime-factor count with multiplicity, `u32`; inputs Positive integer n, `u64`. OEIS A001222.
- [`binomial_transform`](#binomial_transform): returns Transformed terms in `out: &mut [i128]`; inputs Terms a, `&[i128]`; output buffer.
- [`inverse_binomial_transform`](#inverse_binomial_transform): returns Recovered terms in `out: &mut [i128]`; inputs Terms a, `&[i128]`; output buffer.
- [`mobius_transform`](#mobius_transform): returns Transformed terms in `out: &mut [i128]`; inputs Terms a, `&[i128]`; output buffer.
- [`inverse_mobius_transform`](#inverse_mobius_transform): returns Recovered terms in `out: &mut [i128]`; inputs Terms a, `&[i128]`; output buffer.
- [`euler_transform`](#euler_transform): returns Transformed terms in `out: &mut [i128]`; inputs Terms a, `&[i128]`; output and work buffers.
- [`inverse_euler_transform`](#inverse_euler_transform): returns Recovered terms in `out: &mut [i128]`; inputs Terms b, `&[i128]`; output and work buffers.
- [`berlekamp_massey`](#berlekamp_massey): returns Recurrence order L, `usize`; coefficients in `out`; inputs Residues seq, `&[u64]`; prime p, `u64`; buffers.
- [`linear_recurrence_nth`](#linear_recurrence_nth): returns Exact nth term, `i128`; inputs Coefficients and initial terms, `&[i128]`; n, `u64`; work.
- [`linear_recurrence_nth_mod`](#linear_recurrence_nth_mod): returns nth term modulo p, `u64`; inputs Coefficients and initial residues, `&[u64]`; n and p, `u64`; work.
- [`guess_linear_recurrence`](#guess_linear_recurrence): returns Optional order, `Option<usize>`; integer coefficients in `out`; inputs Terms seq, `&[i128]`; output and work buffers.

### `fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Call:**

```rust,ignore
pub fn fibonacci<T: Uint>(n: u32) -> Result<T, Error>
```

**Inputs:**

- `n`: type `u32`; unit none (index); Place of the term, counted from 0. Limits: 0 to `u32::MAX`; result fits `u64` to n = 93, `u128` to n = 186.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). The Fibonacci number F(n).

**Errors:**

- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

`Error` is an enum: a type with named alternatives called variants. It is non-exhaustive, so later releases can add variants. It has three variants:

- `InvalidInput { name, reason }`: `name` is the argument, a `&'static str`. `reason` is a `&'static str` that says what is wrong.
- `Overflow { reason }`: `reason` is a `&'static str`.
- `NoValue { reason }`: `reason` is a `&'static str`.

Use `..` when you match a variant, and add a fallback arm. `Error` implements `Display` and `core::error::Error`.
`Uint` is a trait: a set of operations for a type. It is sealed, so other crates cannot implement it. Only `u64` and `u128` implement it.

**Example:**

```rust
use ricemath_sequences::fibonacci;
fibonacci::<u64>(10)
```

Printed result (the `Debug` form of the value):

```text
Ok(55)
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Call:**

```rust,ignore
pub fn lucas<T: Uint>(n: u32) -> Result<T, Error>
```

**Inputs:**

- `n`: type `u32`; unit none (index); Place of the term, counted from 0. Limits: 0 to `u32::MAX`; L(0) = 2, L(1) = 1.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). The Lucas number L(n).

**Errors:**

- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::lucas;
lucas::<u64>(10)
```

Printed result (the `Debug` form of the value):

```text
Ok(123)
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `fibonacci_into`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Call:**

```rust,ignore
pub fn fibonacci_into<T: Uint>(out: &mut [T]) -> Result<(), Error>
```

**Inputs:**

- `out`: type `&mut [T]`; unit none (terms); Buffer that you give. Its length is the number of terms. Limits: at most 94 terms for `u64`, 187 for `u128`; an empty buffer is allowed.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<(), Error>`. Unit: none (dimensionless). `out[i]` holds F(i) for each place i.

**Errors:**

- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::fibonacci_into;
let mut out = [0_u64; 10];
fibonacci_into(&mut out).map(|()| out)
```

Printed result (the `Debug` form of the value):

```text
Ok([0, 1, 1, 2, 3, 5, 8, 13, 21, 34])
```

**Method:** It adds the two previous terms along the buffer.

### `fibonacci_index`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Call:**

```rust,ignore
pub fn fibonacci_index(x: u128) -> Option<u32>
```

**Inputs:**

- `x`: type `u128`; unit none (term); Number to test. Limits: any `u128`; 1 gives index 1.

**Result:** `Option<u32>`. Unit: none (dimensionless). `Some(n)` when x is the Fibonacci number F(n), and `None` otherwise.

**Errors:**

- None. This function never fails.

**Example:**

```rust
use ricemath_sequences::fibonacci_index;
fibonacci_index(55)
```

Printed result (the `Debug` form of the value):

```text
Some(10)
```

**Method:** It walks up the Fibonacci numbers until it reaches or passes x.

### `binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Call:**

```rust,ignore
pub fn binomial<T: Uint>(n: u64, k: u64) -> Result<T, Error>
```

**Inputs:**

- `n`: type `u64`; unit none (count); Number of things. Limits: 0 to `u64::MAX`.
- `k`: type `u64`; unit none (count); Number to pick. Limits: 0 to `u64::MAX`; k > n gives 0.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). The binomial coefficient C(n, k).

**Errors:**

- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::binomial;
binomial::<u64>(12, 5)
```

Printed result (the `Debug` form of the value):

```text
Ok(792)
```

**Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

### `catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Call:**

```rust,ignore
pub fn catalan<T: Uint>(n: u32) -> Result<T, Error>
```

**Inputs:**

- `n`: type `u32`; unit none (index); Place of the term. Limits: 0 to `u32::MAX`; above 1000 always overflows.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). The Catalan number C(n).

**Errors:**

- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::catalan;
catalan::<u64>(10)
```

Printed result (the `Debug` form of the value):

```text
Ok(16796)
```

**Method:** It builds each term from the term before it with an exact division.

### `bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Call:**

```rust,ignore
pub fn bell<T: Uint>(n: u32) -> Result<T, Error>
```

**Inputs:**

- `n`: type `u32`; unit none (count); Size of the set. Limits: 0 to `u32::MAX`; 64 or more always overflows.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). The Bell number B(n).

**Errors:**

- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::bell;
bell::<u64>(5)
```

Printed result (the `Debug` form of the value):

```text
Ok(52)
```

**Method:** It builds a triangle of sums, row by row, and reads the last entry.

### `stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Call:**

```rust,ignore
pub fn stirling2<T: Uint>(n: u32, k: u32) -> Result<T, Error>
```

**Inputs:**

- `n`: type `u32`; unit none (count); Number of things. Limits: 0 to 65535.
- `k`: type `u32`; unit none (count); Number of groups. Limits: 0 to `u32::MAX`; k > n gives 0.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). The Stirling number of the second kind S(n, k).

**Errors:**

- `InvalidInput`: `n` is more than 65535. To fix it: Pass `n` of 65535 or less.
- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::stirling2;
stirling2::<u64>(5, 2)
```

Printed result (the `Debug` form of the value):

```text
Ok(15)
```

**Method:** It updates a narrow band of values with an exact sum for each group.

### `stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Call:**

```rust,ignore
pub fn stirling1<T: Uint>(n: u32, k: u32) -> Result<T, Error>
```

**Inputs:**

- `n`: type `u32`; unit none (count); Number of things. Limits: 0 to 65535.
- `k`: type `u32`; unit none (count); Number of cycles. Limits: 0 to `u32::MAX`; k > n gives 0.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). The unsigned Stirling number of the first kind c(n, k).

**Errors:**

- `InvalidInput`: `n` is more than 65535. To fix it: Pass `n` of 65535 or less.
- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::stirling1;
stirling1::<u64>(5, 2)
```

Printed result (the `Debug` form of the value):

```text
Ok(50)
```

**Method:** It updates a narrow band of values with an exact sum for each cycle.

### `factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Call:**

```rust,ignore
pub fn factorial<T: Uint>(n: u32) -> Result<T, Error>
```

**Inputs:**

- `n`: type `u32`; unit none (count); The number n. Limits: 0 to `u32::MAX`; 0! = 1; result fits `u64` to 20!, `u128` to 34!.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). n!

**Errors:**

- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::factorial;
factorial::<u64>(10)
```

Printed result (the `Debug` form of the value):

```text
Ok(3628800)
```

**Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

### `double_factorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Call:**

```rust,ignore
pub fn double_factorial<T: Uint>(n: u32) -> Result<T, Error>
```

**Inputs:**

- `n`: type `u32`; unit none (count); The number n. Limits: 0 to `u32::MAX`; 0!! = 1.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). n!!

**Errors:**

- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::double_factorial;
double_factorial::<u64>(9)
```

Printed result (the `Debug` form of the value):

```text
Ok(945)
```

**Method:** It multiplies every second number with checked arithmetic.

### `subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Call:**

```rust,ignore
pub fn subfactorial<T: Uint>(n: u32) -> Result<T, Error>
```

**Inputs:**

- `n`: type `u32`; unit none (count); The number n. Limits: 0 to `u32::MAX`.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). The subfactorial !n.

**Errors:**

- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::subfactorial;
subfactorial::<u64>(5)
```

Printed result (the `Debug` form of the value):

```text
Ok(44)
```

**Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

### `polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Call:**

```rust,ignore
pub fn polygonal<T: Uint>(s: u32, n: u64) -> Result<T, Error>
```

**Inputs:**

- `s`: type `u32`; unit none (count); Number of sides. Limits: 3 to `u32::MAX`.
- `n`: type `u64`; unit none (index); Place of the term. Limits: 0 to `u64::MAX`.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). The n-th s-gonal number.

**Errors:**

- `InvalidInput`: `s` is less than 3. To fix it: Pass `s` of 3 or more.
- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::polygonal;
polygonal::<u64>(5, 4)
```

Printed result (the `Debug` form of the value):

```text
Ok(22)
```

**Method:** It uses the closed formula for the sum of an arithmetic series.

### `pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Call:**

```rust,ignore
pub fn pyramidal<T: Uint>(s: u32, n: u64) -> Result<T, Error>
```

**Inputs:**

- `s`: type `u32`; unit none (count); Number of sides. Limits: 3 to `u32::MAX`.
- `n`: type `u64`; unit none (count); Number of layers. Limits: 0 to `u64::MAX`; 0 layers give 0.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). The s-gonal pyramidal number.

**Errors:**

- `InvalidInput`: `s` is less than 3. To fix it: Pass `s` of 3 or more.
- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::pyramidal;
pyramidal::<u64>(3, 4)
```

Printed result (the `Debug` form of the value):

```text
Ok(20)
```

**Method:** It sums the polygon layers with an exact formula.

### `polygonal_index`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Call:**

```rust,ignore
pub fn polygonal_index(s: u32, x: u64) -> Result<Option<u64>, Error>
```

**Inputs:**

- `s`: type `u32`; unit none (count); Number of sides. Limits: 3 to `u32::MAX`.
- `x`: type `u64`; unit none (term); Number to test. Limits: 0 to `u64::MAX`.

**Result:** `Result<Option<u64>, Error>`. Unit: none (dimensionless). `Some(n)` when x is the n-th s-gonal number, and `None` otherwise.

**Errors:**

- `InvalidInput`: `s` is less than 3. To fix it: Pass `s` of 3 or more.

**Example:**

```rust
use ricemath_sequences::polygonal_index;
polygonal_index(3, 21)
```

Printed result (the `Debug` form of the value):

```text
Ok(Some(6))
```

**Method:** It solves the polygon formula for n and checks the answer.

### `partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Call:**

```rust,ignore
pub fn partitions_into<T: Uint>(out: &mut [T]) -> Result<(), Error>
```

**Inputs:**

- `out`: type `&mut [T]`; unit none (terms); Buffer that you give. Its length is the number of terms; the largest n is length - 1. Limits: at most 417 terms for `u64`, 1459 for `u128`; an empty buffer is allowed.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<(), Error>`. Unit: none (dimensionless). `out[n]` holds p(n), the number of partitions of n.

**Errors:**

- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::partitions_into;
let mut out = [0_u64; 10];
partitions_into(&mut out).map(|()| out)
```

Printed result (the `Debug` form of the value):

```text
Ok([1, 1, 2, 3, 5, 7, 11, 15, 22, 30])
```

**Method:** It adds each part size in turn, with exact sums.

### `distinct_partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Call:**

```rust,ignore
pub fn distinct_partitions_into<T: Uint>(
    out: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

- `out`: type `&mut [T]`; unit none (terms); Buffer that you give. Its length is the number of terms. Limits: at most 792 terms for `u64`, 2822 for `u128`; an empty buffer is allowed.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<(), Error>`. Unit: none (dimensionless). `out[n]` holds q(n), the number of partitions of n into different parts.

**Errors:**

- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::distinct_partitions_into;
let mut out = [0_u64; 10];
distinct_partitions_into(&mut out).map(|()| out)
```

Printed result (the `Debug` form of the value):

```text
Ok([1, 1, 1, 2, 2, 3, 4, 5, 6, 8])
```

**Method:** It adds each part size in turn, in reverse order, with exact sums.

### `is_prime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Call:**

```rust,ignore
pub fn is_prime(n: u64) -> bool
```

**Inputs:**

- `n`: type `u64`; unit none (count); Number to test. Limits: any `u64`; below 2 is not prime.

**Result:** `bool`. Unit: none (dimensionless). `true` or `false`. The answer is exact for every `u64`.

**Errors:**

- None. This function never fails.

**Example:**

```rust
use ricemath_sequences::is_prime;
is_prime(97)
```

Printed result (the `Debug` form of the value):

```text
true
```

**Method:** It uses a fixed test that is correct for every `u64`.

### `next_prime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Call:**

```rust,ignore
pub fn next_prime(mut n: u64) -> Result<u64, Error>
```

**Inputs:**

- `n`: type `u64`; unit none (count); Lower bound. The answer is above n, also when n is prime. Limits: any `u64`.

**Result:** `Result<u64, Error>`. Unit: none (dimensionless). The smallest prime above n.

**Errors:**

- `Overflow`: No larger prime fits in `u64`. The largest `u64` prime is 18446744073709551557. To fix it: Pass a smaller `n`.

**Example:**

```rust
use ricemath_sequences::next_prime;
next_prime(100)
```

Printed result (the `Debug` form of the value):

```text
Ok(101)
```

**Method:** It tests n+1, n+2 and so on until it finds a prime.

### `prev_prime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Call:**

```rust,ignore
pub fn prev_prime(mut n: u64) -> Result<u64, Error>
```

**Inputs:**

- `n`: type `u64`; unit none (count); Upper bound. The answer is below n. Limits: 3 to `u64::MAX`.

**Result:** `Result<u64, Error>`. Unit: none (dimensionless). The largest prime below n.

**Errors:**

- `NoValue`: `n` is 2 or less, so no prime exists below it. To fix it: Pass `n` of 3 or more.

**Example:**

```rust
use ricemath_sequences::prev_prime;
prev_prime(100)
```

Printed result (the `Debug` form of the value):

```text
Ok(97)
```

**Method:** It tests n-1, n-2 and so on down until it finds a prime.

### `primes_into`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Call:**

```rust,ignore
pub fn primes_into(out: &mut [u64])
```

**Inputs:**

- `out`: type `&mut [u64]`; unit none (primes); Buffer that you give. Its length is the number of primes. Limits: any length, also empty.

**Result:** `()`. Unit: none (dimensionless). `out[i]` holds the (i+1)-th prime, so `out[0]` is 2.

**Errors:**

- None. This function never fails.

**Example:**

```rust
use ricemath_sequences::primes_into;
let mut out = [0_u64; 8];
primes_into(&mut out);
out
```

Printed result (the `Debug` form of the value):

```text
[2, 3, 5, 7, 11, 13, 17, 19]
```

**Method:** It walks the primes in order with a prime test.

### `nth_prime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Call:**

```rust,ignore
pub fn nth_prime(n: u32) -> Result<u64, Error>
```

**Inputs:**

- `n`: type `u32`; unit none (index); Place of the prime, counted from 1. Limits: 1 to `u32::MAX`.

**Result:** `Result<u64, Error>`. Unit: none (dimensionless). The n-th prime.

**Errors:**

- `InvalidInput`: `n` is 0. To fix it: Pass `n` of 1 or more.
- `Overflow`: The n-th prime does not fit in `u64`. To fix it: Pass a smaller `n`.

**Example:**

```rust
use ricemath_sequences::nth_prime;
nth_prime(10)
```

Printed result (the `Debug` form of the value):

```text
Ok(29)
```

**Method:** It walks the primes in order and counts them.

### `totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Call:**

```rust,ignore
pub fn totient(n: u64) -> Result<u64, Error>
```

**Inputs:**

- `n`: type `u64`; unit none (count); The number n. Limits: 1 to `u64::MAX`.

**Result:** `Result<u64, Error>`. Unit: none (dimensionless). Euler's totient of n.

**Errors:**

- `InvalidInput`: `n` is 0. To fix it: Pass `n` of 1 or more.

**Example:**

```rust
use ricemath_sequences::totient;
totient(36)
```

Printed result (the `Debug` form of the value):

```text
Ok(12)
```

**Method:** It splits n into prime factors and applies the product formula.

### `mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Call:**

```rust,ignore
pub fn mobius(n: u64) -> Result<i8, Error>
```

**Inputs:**

- `n`: type `u64`; unit none (count); The number n. Limits: 1 to `u64::MAX`.

**Result:** `Result<i8, Error>`. Unit: none (dimensionless). The Moebius value: -1, 0 or 1.

**Errors:**

- `InvalidInput`: `n` is 0. To fix it: Pass `n` of 1 or more.

**Example:**

```rust
use ricemath_sequences::mobius;
mobius(30)
```

Printed result (the `Debug` form of the value):

```text
Ok(-1)
```

**Method:** It splits n into prime factors and looks at their powers.

### `divisor_count`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Call:**

```rust,ignore
pub fn divisor_count(n: u64) -> Result<u64, Error>
```

**Inputs:**

- `n`: type `u64`; unit none (count); The number n. Limits: 1 to `u64::MAX`.

**Result:** `Result<u64, Error>`. Unit: none (dimensionless). The number of divisors of n.

**Errors:**

- `InvalidInput`: `n` is 0. To fix it: Pass `n` of 1 or more.

**Example:**

```rust
use ricemath_sequences::divisor_count;
divisor_count(36)
```

Printed result (the `Debug` form of the value):

```text
Ok(9)
```

**Method:** It splits n into prime factors and multiplies the powers plus 1.

### `divisor_sigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Call:**

```rust,ignore
pub fn divisor_sigma<T: Uint>(k: u32, n: u64) -> Result<T, Error>
```

**Inputs:**

- `k`: type `u32`; unit none (power); The power of each divisor. 0 gives the divisor count. Limits: 0 to `u32::MAX`.
- `n`: type `u64`; unit none (count); The number n. Limits: 1 to `u64::MAX`.

`T` is `u64` or `u128`. Choose the output type with `::<u64>` or `::<u128>`.

**Result:** `Result<T, Error>`. Unit: none (dimensionless). The sum of d to the power k, over all divisors d of n.

**Errors:**

- `InvalidInput`: `n` is 0. To fix it: Pass `n` of 1 or more.
- `Overflow`: A result does not fit the output type. Choose `u128` for a larger range, or use smaller inputs.

**Example:**

```rust
use ricemath_sequences::divisor_sigma;
divisor_sigma::<u64>(1, 12)
```

Printed result (the `Debug` form of the value):

```text
Ok(28)
```

**Method:** It splits n into prime factors and multiplies the sum for each prime.

### `omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Call:**

```rust,ignore
pub fn omega(n: u64) -> Result<u32, Error>
```

**Inputs:**

- `n`: type `u64`; unit none (count); The number n. Limits: 1 to `u64::MAX`.

**Result:** `Result<u32, Error>`. Unit: none (dimensionless). The number of different prime factors.

**Errors:**

- `InvalidInput`: `n` is 0. To fix it: Pass `n` of 1 or more.

**Example:**

```rust
use ricemath_sequences::omega;
omega(60)
```

Printed result (the `Debug` form of the value):

```text
Ok(3)
```

**Method:** It splits n into prime factors and counts them once each.

### `big_omega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Call:**

```rust,ignore
pub fn big_omega(n: u64) -> Result<u32, Error>
```

**Inputs:**

- `n`: type `u64`; unit none (count); The number n. Limits: 1 to `u64::MAX`.

**Result:** `Result<u32, Error>`. Unit: none (dimensionless). The number of prime factors with repeats.

**Errors:**

- `InvalidInput`: `n` is 0. To fix it: Pass `n` of 1 or more.

**Example:**

```rust
use ricemath_sequences::big_omega;
big_omega(60)
```

Printed result (the `Debug` form of the value):

```text
Ok(4)
```

**Method:** It splits n into prime factors and adds the powers.

### `binomial_transform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Call:**

```rust,ignore
pub fn binomial_transform(
    a: &[i128],
    out: &mut [i128],
) -> Result<(), Error>
```

**Inputs:**

- `a`: type `&[i128]`; unit none (terms); Input terms, counted from index 0. Limits: at most 128 terms.
- `out`: type `&mut [i128]`; unit none (terms); Buffer for the answer. Limits: at least as long as `a`.

**Result:** `Result<(), Error>`. Unit: none (dimensionless). `out` holds the transformed terms.

**Errors:**

- `InvalidInput`: `a` has more than 128 terms. To fix it: Pass at most 128 terms.
- `InvalidInput`: A buffer is shorter than `a`. To fix it: Give each buffer at least as many places as the input.
- `Overflow`: A checked product or partial sum does not fit `i128`. A later cancellation can make the final result fit. Use smaller terms or coefficients to keep each step in range.

**Example:**

```rust
use ricemath_sequences::binomial_transform;
let mut out = [0_i128; 4];
binomial_transform(&[1, 2, 3, 4], &mut out).map(|()| out)
```

Printed result (the `Debug` form of the value):

```text
Ok([1, 3, 8, 20])
```

**Method:** It sums each term with its binomial weight, with checked arithmetic.

### `inverse_binomial_transform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Call:**

```rust,ignore
pub fn inverse_binomial_transform(
    a: &[i128],
    out: &mut [i128],
) -> Result<(), Error>
```

**Inputs:**

- `a`: type `&[i128]`; unit none (terms); Input terms, counted from index 0. Limits: at most 128 terms.
- `out`: type `&mut [i128]`; unit none (terms); Buffer for the answer. Limits: at least as long as `a`.

**Result:** `Result<(), Error>`. Unit: none (dimensionless). `out` holds the original terms.

**Errors:**

- `InvalidInput`: `a` has more than 128 terms. To fix it: Pass at most 128 terms.
- `InvalidInput`: A buffer is shorter than `a`. To fix it: Give each buffer at least as many places as the input.
- `Overflow`: A checked product or partial sum does not fit `i128`. A later cancellation can make the final result fit. Use smaller terms or coefficients to keep each step in range.

**Example:**

```rust
use ricemath_sequences::inverse_binomial_transform;
let mut out = [0_i128; 4];
inverse_binomial_transform(&[1, 3, 7, 15], &mut out).map(|()| out)
```

Printed result (the `Debug` form of the value):

```text
Ok([1, 2, 2, 2])
```

**Method:** It sums each term with its binomial weight and an alternating sign.

### `mobius_transform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Call:**

```rust,ignore
pub fn mobius_transform(
    a: &[i128],
    out: &mut [i128],
) -> Result<(), Error>
```

**Inputs:**

- `a`: type `&[i128]`; unit none (terms); Input terms. `a[0]` is the term with index 1. Limits: any length.
- `out`: type `&mut [i128]`; unit none (terms); Buffer for the answer. Limits: at least as long as `a`.

**Result:** `Result<(), Error>`. Unit: none (dimensionless). `out` holds the transformed terms.

**Errors:**

- `InvalidInput`: A buffer is shorter than `a`. To fix it: Give each buffer at least as many places as the input.
- `Overflow`: A checked product or partial sum does not fit `i128`. A later cancellation can make the final result fit. Use smaller terms or coefficients to keep each step in range.

**Example:**

```rust
use ricemath_sequences::mobius_transform;
let mut out = [0_i128; 6];
mobius_transform(&[1, 2, 3, 4, 5, 6], &mut out).map(|()| out)
```

Printed result (the `Debug` form of the value):

```text
Ok([1, 1, 2, 2, 4, 2])
```

**Method:** It sums each term with the Moebius value of the quotient.

### `inverse_mobius_transform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Call:**

```rust,ignore
pub fn inverse_mobius_transform(
    a: &[i128],
    out: &mut [i128],
) -> Result<(), Error>
```

**Inputs:**

- `a`: type `&[i128]`; unit none (terms); Input terms. `a[0]` is the term with index 1. Limits: any length.
- `out`: type `&mut [i128]`; unit none (terms); Buffer for the answer. Limits: at least as long as `a`.

**Result:** `Result<(), Error>`. Unit: none (dimensionless). `out` holds the summed terms.

**Errors:**

- `InvalidInput`: A buffer is shorter than `a`. To fix it: Give each buffer at least as many places as the input.
- `Overflow`: A checked product or partial sum does not fit `i128`. A later cancellation can make the final result fit. Use smaller terms or coefficients to keep each step in range.

**Example:**

```rust
use ricemath_sequences::inverse_mobius_transform;
let mut out = [0_i128; 6];
inverse_mobius_transform(&[1, 1, 2, 2, 4, 2], &mut out).map(|()| out)
```

Printed result (the `Debug` form of the value):

```text
Ok([1, 2, 3, 4, 5, 6])
```

**Method:** It adds the terms at every divisor of each place.

### `euler_transform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Call:**

```rust,ignore
pub fn euler_transform(
    a: &[i128],
    out: &mut [i128],
    work: &mut [i128],
) -> Result<(), Error>
```

**Inputs:**

- `a`: type `&[i128]`; unit none (terms); Input terms. `a[0]` is the term with index 1. Limits: any length.
- `out`: type `&mut [i128]`; unit none (terms); Buffer for the answer. Limits: at least as long as `a`.
- `work`: type `&mut [i128]`; unit none (terms); Scratch buffer. Limits: at least as long as `a`.

**Result:** `Result<(), Error>`. Unit: none (dimensionless). `out[0]` holds the first output term (index 1).

**Errors:**

- `InvalidInput`: A buffer is shorter than `a`. To fix it: Give each buffer at least as many places as the input.
- `Overflow`: A checked product or partial sum does not fit `i128`. A later cancellation can make the final result fit. Use smaller terms or coefficients to keep each step in range.

**Example:**

```rust
use ricemath_sequences::euler_transform;
let mut out = [0_i128; 6];
let mut work = [0_i128; 6];
euler_transform(&[1; 6], &mut out, &mut work).map(|()| out)
```

Printed result (the `Debug` form of the value):

```text
Ok([1, 2, 3, 5, 7, 11])
```

**Method:** It builds the output with a sum over divisors and an exact division.

### `inverse_euler_transform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Call:**

```rust,ignore
pub fn inverse_euler_transform(
    b: &[i128],
    out: &mut [i128],
    work: &mut [i128],
) -> Result<(), Error>
```

**Inputs:**

- `b`: type `&[i128]`; unit none (terms); Input terms. `b[0]` is the term with index 1. Limits: any length.
- `out`: type `&mut [i128]`; unit none (terms); Buffer for the answer. Limits: at least as long as `b`.
- `work`: type `&mut [i128]`; unit none (terms); Scratch buffer. Limits: at least as long as `b`.

**Result:** `Result<(), Error>`. Unit: none (dimensionless). `out[0]` holds the first recovered term (index 1).

**Errors:**

- `InvalidInput`: A buffer is shorter than `b`. To fix it: Give each buffer at least as many places as the input.
- `Overflow`: A checked product or partial sum does not fit `i128`. A later cancellation can make the final result fit. Use smaller terms or coefficients to keep each step in range.

**Example:**

```rust
use ricemath_sequences::inverse_euler_transform;
let mut out = [0_i128; 6];
let mut work = [0_i128; 6];
inverse_euler_transform(&[1, 3, 6, 13, 24, 48], &mut out, &mut work)
    .map(|()| out)
```

Printed result (the `Debug` form of the value):

```text
Ok([1, 2, 3, 4, 5, 6])
```

**Method:** It solves for each term in turn with exact arithmetic.

### `berlekamp_massey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Call:**

```rust,ignore
pub fn berlekamp_massey(
    seq: &[u64],
    p: u64,
    out: &mut [u64],
    work: &mut [u64],
) -> Result<usize, Error>
```

**Inputs:**

- `seq`: type `&[u64]`; unit none (residues); The terms of the sequence. Limits: each below `p`.
- `p`: type `u64`; unit none (modulus); The prime modulus. Limits: a prime, 2 to `u64::MAX`.
- `out`: type `&mut [u64]`; unit none (coefficients); Buffer for the coefficients. Limits: at least `seq.len()` places.
- `work`: type `&mut [u64]`; unit none (residues); Scratch buffer. Limits: at least `2 * seq.len() + 2` places.

**Result:** `Result<usize, Error>`. Unit: none (dimensionless). The length L of the rule. The first L places of `out` hold its coefficients.

**Errors:**

- `InvalidInput`: `p` is not prime, or a term of `seq` is `p` or more. To fix it: Pass a prime `p` and terms below `p`.
- `InvalidInput`: `out` or `work` is too short. To fix it: Use the buffer lengths in the table above.

**Example:**

```rust
use ricemath_sequences::berlekamp_massey;
let seq = [1, 1, 2, 3, 5, 8, 13, 21];
let mut out = [0_u64; 8];
let mut work = [0_u64; 18];
berlekamp_massey(&seq, 101, &mut out, &mut work)
    .map(|order| (order, out))
```

Printed result (the `Debug` form of the value):

```text
Ok((2, [1, 1, 0, 0, 0, 0, 0, 0]))
```

**Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

### `linear_recurrence_nth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Call:**

```rust,ignore
pub fn linear_recurrence_nth(
    coeffs: &[i128],
    init: &[i128],
    n: u64,
    work: &mut [i128],
) -> Result<i128, Error>
```

**Inputs:**

- `coeffs`: type `&[i128]`; unit none (coefficients); Coefficients. The one for the previous term comes first. Limits: not empty.
- `init`: type `&[i128]`; unit none (terms); The first terms. Limits: same length as `coeffs`.
- `n`: type `u64`; unit none (index); Place of the term, counted from 0. Limits: 0 to `u64::MAX`; the work grows with n.
- `work`: type `&mut [i128]`; unit none (terms); Scratch buffer. Limits: at least `coeffs.len()` places.

**Result:** `Result<i128, Error>`. Unit: none (dimensionless). The exact term a(n) as an `i128`.

**Errors:**

- `InvalidInput`: `coeffs` is empty, `init` has another length, or `work` is too short. To fix it: Pass at least 1 coefficient, as many initial terms, and a long enough `work`.
- `Overflow`: A checked product or partial sum does not fit `i128`. A later cancellation can make the final result fit. Use smaller terms or coefficients to keep each step in range.

**Example:**

```rust
use ricemath_sequences::linear_recurrence_nth;
let mut work = [0_i128; 2];
linear_recurrence_nth(&[1, 1], &[0, 1], 10, &mut work)
```

Printed result (the `Debug` form of the value):

```text
Ok(55)
```

**Method:** It starts from the initial terms and applies the recurrence with checked arithmetic until index n.

### `linear_recurrence_nth_mod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Call:**

```rust,ignore
pub fn linear_recurrence_nth_mod(
    coeffs: &[u64],
    init: &[u64],
    n: u64,
    p: u64,
    work: &mut [u64],
) -> Result<u64, Error>
```

**Inputs:**

- `coeffs`: type `&[u64]`; unit none (residues); Coefficients. The one for the previous term comes first. Limits: not empty; each below `p`.
- `init`: type `&[u64]`; unit none (residues); The first terms. Limits: same length as `coeffs`; each below `p`.
- `n`: type `u64`; unit none (index); Place of the term, counted from 0. Limits: 0 to `u64::MAX`.
- `p`: type `u64`; unit none (modulus); The modulus. Limits: 2 to `u64::MAX`; need not be prime.
- `work`: type `&mut [u64]`; unit none (residues); Scratch buffer. Limits: at least `4 * coeffs.len()` places.

**Result:** `Result<u64, Error>`. Unit: none (dimensionless). The term a(n) modulo `p`.

**Errors:**

- `InvalidInput`: `p` is less than 2, `coeffs` is empty, a coefficient or initial term is `p` or more, `init` has another length, or `work` is too short. To fix it: Fix the argument that the cause names.

**Example:**

```rust
use ricemath_sequences::linear_recurrence_nth_mod;
let mut work = [0_u64; 8];
linear_recurrence_nth_mod(
    &[1, 1],
    &[0, 1],
    1_000_000,
    1_000_000_007,
    &mut work,
)
```

Printed result (the `Debug` form of the value):

```text
Ok(918091266)
```

**Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

### `guess_linear_recurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Call:**

```rust,ignore
pub fn guess_linear_recurrence(
    seq: &[i128],
    out: &mut [i128],
    work: &mut [u64],
) -> Result<Option<usize>, Error>
```

**Inputs:**

- `seq`: type `&[i128]`; unit none (terms); The terms of the sequence. Limits: any length.
- `out`: type `&mut [i128]`; unit none (coefficients); Buffer for the coefficients. Limits: at least `seq.len()` places.
- `work`: type `&mut [u64]`; unit none (residues); Scratch buffer. Limits: at least `5 * seq.len() + 2` places.

**Result:** `Result<Option<usize>, Error>`. Unit: none (dimensionless). `Some(L)` when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of `out` hold the coefficients. It gives `None` when no such rule exists.

**Errors:**

- `InvalidInput`: `out` or `work` is too short. To fix it: Use the buffer lengths in the table above.
- `Overflow`: A checked product or partial sum does not fit `i128`. A later cancellation can make the final result fit. Use smaller terms or coefficients to keep each step in range.

**Example:**

```rust
use ricemath_sequences::guess_linear_recurrence;
let seq = [1, 1, 2, 3, 5, 8, 13, 21, 34, 55];
let mut out = [0_i128; 10];
let mut work = [0_u64; 52];
guess_linear_recurrence(&seq, &mut out, &mut work)
    .map(|order| (order, out))
```

Printed result (the `Debug` form of the value):

```text
Ok((Some(2), [1, 1, 0, 0, 0, 0, 0, 0, 0, 0]))
```

**Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

### `is_prime_u128`

**In plain words:** Tells you if a number up to 128 bits is prime. Use it for numbers above 64 bits.

**Call:**

```rust,ignore
pub fn is_prime_u128(n: u128) -> PrimeTest
```

**Inputs:**

- `n`: type `u128`; unit none (count); Number to test. Limits: any `u128`.

**Result:** `PrimeTest`. Unit: none (dimensionless). `Composite` and `Prime` are exact. `ProbablePrime` means that the number passed the Baillie-PSW test; no composite that passes is known, but there is no proof.

**Errors:**

- None. This function never fails.

**Example:**

```rust
use ricemath_sequences::factor::is_prime_u128;
is_prime_u128((1_u128 << 127) - 1)
```

Printed result (the `Debug` form of the value):

```text
ProbablePrime
```

**Method:** Below 2^64 it uses the exact test of the crate. Above, it divides by small primes, then runs a strong test to base 2, a square check and a strong Lucas test with the parameters of Selfridge (the Baillie-PSW test).

### `factor`

**In plain words:** Gives the prime factors of a number with their exponents. Use it to see what a number is made of.

**Call:**

```rust,ignore
pub fn factor(n: u64, out: &mut [(u64, u32)]) -> Result<usize, Error>
```

**Inputs:**

- `n`: type `u64`; unit none (count); Number to split. Limits: 1 to `u64::MAX`.
- `out`: type `&mut [(u64, u32)]`; unit none; Receives the pairs (prime, exponent). Limits: 15 entries are always enough.

**Result:** `Result<usize, Error>`. Unit: none (count). The number of pairs written, in rising prime order; 1 gives 0.

**Errors:**

- `InvalidInput`: `n` is 0, or `out` is shorter than the number of primes. To fix it: Pass `n` of 1 or more and `out` of 15 entries.

**Example:**

```rust
use ricemath_sequences::factor::factor;
let mut out = [(0_u64, 0_u32); 15];
let k = factor(360, &mut out).unwrap();
out[..k].to_vec()
```

Printed result (the `Debug` form of the value):

```text
[(2, 3), (3, 2), (5, 1)]
```

**Method:** It divides by small primes, then uses the rho method of Pollard with the cycle search of Brent and a prime test on each part. The start values are fixed.

### `factor_u128`

**In plain words:** Splits a number up to 128 bits into primes within a step limit. Use it for large numbers when a part may stay unsplit.

**Call:**

```rust,ignore
pub fn factor_u128(n: u128, max_steps: u64, out: &mut [(u128, u32)]) -> Result<Factored, Error>
```

**Inputs:**

- `n`: type `u128`; unit none (count); Number to split. Limits: 1 to `u128::MAX`.
- `max_steps`: type `u64`; unit none (count); Limit of the steps of the rho method. Limits: any `u64`.
- `out`: type `&mut [(u128, u32)]`; unit none; Receives the pairs (prime, exponent). Limits: 26 entries are always enough.

**Result:** `Result<Factored, Error>`. Unit: none. The count of pairs written and the part `rest` that is not split (1 when complete). Factors above 2^64 are probable primes.

**Errors:**

- `InvalidInput`: `n` is 0, or `out` is too short. To fix it: Pass `n` of 1 or more and `out` of 26 entries.

**Example:**

```rust
use ricemath_sequences::factor::factor_u128;
let mut out = [(0_u128, 0_u32); 26];
let r = factor_u128(1_u128 << 100, 1000, &mut out).unwrap();
(r.count, r.rest, out[0])
```

Printed result (the `Debug` form of the value):

```text
(1, 1, (2, 100))
```

**Method:** It divides by small primes, tests each part with the Baillie-PSW test and splits the rest with the rho method of Pollard in the form of Brent, up to the step limit.

### `radical`

**In plain words:** Gives the product of the different primes of a number. Use it in the abc conjecture and in number theory.

**Call:**

```rust,ignore
pub fn radical(n: u64) -> Result<u64, Error>
```

**Inputs:**

- `n`: type `u64`; unit none (count); The number n. Limits: 1 to `u64::MAX`.

**Result:** `Result<u64, Error>`. Unit: none (dimensionless). The product of the different primes of n.

**Errors:**

- `InvalidInput`: `n` is 0. To fix it: Pass `n` of 1 or more.

**Example:**

```rust
use ricemath_sequences::factor::radical;
radical(360)
```

Printed result (the `Debug` form of the value):

```text
Ok(30)
```

**Method:** It factors n and multiplies the different primes.

### `abc_quality`

**In plain words:** Rates a triple a + b = c by how small its radical is. Use it to find good abc triples.

**Call:**

```rust,ignore
pub fn abc_quality(a: u64, b: u64, c: u64) -> Result<f64, Error>
```

**Inputs:**

- `a`: type `u64`; unit none (count); First part. Limits: 1 or more, coprime to b.
- `b`: type `u64`; unit none (count); Second part. Limits: 1 or more.
- `c`: type `u64`; unit none (count); The sum. Limits: must equal a + b.

**Result:** `Result<f64, Error>`. Unit: none (dimensionless). ln c / (ln rad a + ln rad b + ln rad c), within a few ulp.

**Errors:**

- `InvalidInput`: `a` or `b` is 0, `a` and `b` share a factor, or `a + b` is not `c`. To fix it: Pass a coprime pair and their sum.
- `Overflow`: `a + b` does not fit in `u64`. To fix it: Pass smaller values.

**Example:**

```rust
use ricemath_sequences::factor::abc_quality;
abc_quality(2, 59_049 * 109, 23_u64.pow(5)).map(|q| (q * 1e6).round())
```

Printed result (the `Debug` form of the value):

```text
Ok(1629912.0)
```

**Method:** It takes the logarithms of the exact radicals and divides ln c by their sum.

## Errors

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`. Use `..` when you match a variant. Include a fallback arm when you match the enum.

- `InvalidInput { name, reason }`: an argument is outside its domain, or a buffer is too short. Input checks run first, in the documented order.
- `Overflow { reason }`: the exact result does not fit. A documented intermediate product or partial sum can also cause it. Transforms and exact recurrences can fail when the final result would fit.
- `NoValue { reason }`: `prev_prime(n)` has no result for n <= 2.

Membership functions return `None` for a nonmember. Recurrence guessing returns `Ok(None)` when it finds no supported integer recurrence.

Input rules:

- Multiplicative number-theory functions require n > 0.
- Polygonal functions require s >= 3.
- Stirling functions require n <= 65_535.
- Binomial transforms accept at most 128 terms.
- A transform output buffer must hold the input length.
- Binomial transforms use zero-based indexes. Moebius and Euler transforms use one-based indexes.
- Euler transforms also need a work buffer at least as long as the input.
- Berlekamp-Massey requires a prime p and input residues below p. For N input terms, supply output length >= N and work length >= 2N + 2.
- Recurrence guessing needs output length >= N and work length >= 5N + 2. It checks only the terms that you supply, not future terms.
- Exact recurrence evaluation needs nonempty coefficients and the same number of initial terms. Its work length must be at least the order L.
- Modular evaluation permits a composite p >= 2. Coefficients and initial terms must be below p. The work length must be at least 4L.
- Prefix fills accept empty slices.
- Buffer contents after an overflow are unspecified.

## Number types

Each function `name` takes `f64`; `name_f32` takes `f32` and rounds once; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. For example, `factorial(5.0)` gives `120.0`, `factorial_f32(5.0_f32)` gives `120.0`, `factorial_u(5.0)` gives `120.0`, and `factorial_ratio(5)` gives the exact ratio `120/1`. A ratio result is exact when the function has an exact formula in `docs/number-forms.tsv`; otherwise it is rounded once to `f64`. A 64-bit integer that `f64` cannot hold is an error. The full list is in `docs/number-forms.tsv`.

## Accuracy

Every successful result is exact. The checks use integer equality, not an error tolerance. The largest error is 0.

[The validation report](https://github.com/ricemath/ricemath-sequences/blob/main/docs/validation-report.json) records 67 function and type entries across 47 functions. It has 5641 replays of stored results. These include 520 explicit error rows and 1162 additional u64 type-overflow rows.

What was compared:

- Each result was compared with the exact definition, calculated in Python integers.
- A second, independent exact method checked those values when they were made.
- The tests hold 2596 successful sympy comparisons (sympy is a Python maths library). Checks for `u64` and `u128` count separately.
- Rust tests check identities, inverse transforms, membership and type agreement.

The report does not count the identity checks or the second method separately. These counts describe the coverage of the checks. They are not a speed benchmark or a proof for all inputs.

## Sources

The code is new. It follows the mathematical definitions. It uses these methods: checked addition and multiplication recurrences, coin-change products for partitions, the strong probable-prime (Miller-Rabin) test, Pollard's rho method for factors, Massey's shift-register algorithm, Fiduccia's method and the Chinese remainder lift. No upstream code is ported.

The sources are named in plain words: J. L. Massey (1969), C. M. Fiduccia (1985), the Miller-Rabin test, Euler's pentagonal number theorem, the OEIS (for A-numbers only, with no data copied) and sympy 1.14.0 (to make check values only). For the text of each source, no page number is claimed.

[PROVENANCE.md](https://github.com/ricemath/ricemath-sequences/blob/main/PROVENANCE.md) has the details, with a table that shows what was read.

## Release notes

The newest release is first. [The full CHANGELOG.md](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md) has every entry.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-08)

- A new release of the `ricemath-sequences` crate on crates.io. It keeps the 38 functions of 0.1.0.

### 0.1.0 (2026-12-08)

- First release on crates.io as `ricemath-sequences`. The crate has no dependency.
- 38 functions for exact sequence values. Each function is available at the crate root:
  - Fibonacci: `fibonacci`, `lucas`, `fibonacci_into`, `fibonacci_index`.
  - Counting: `binomial`, `catalan`, `bell`, `stirling2`, `stirling1`.
  - Factorials and figurate numbers: `factorial`, `double_factorial`, `subfactorial`, `polygonal`, `pyramidal`, `polygonal_index`.
  - Partitions: `partitions_into`, `distinct_partitions_into`.
  - Primes: `is_prime`, `next_prime`, `prev_prime`, `primes_into`, `nth_prime`.
  - Divisors: `totient`, `mobius`, `divisor_count`, `divisor_sigma`, `omega`, `big_omega`.
  - Transforms: `binomial_transform`, `inverse_binomial_transform`, `mobius_transform`, `inverse_mobius_transform`, `euler_transform`, `inverse_euler_transform`.
  - Recurrences: `berlekamp_massey`, `linear_recurrence_nth`, `linear_recurrence_nth_mod`, `guess_linear_recurrence`.
- Every result is exact. A result that does not fit the output type gives an `Overflow` error and never a wrong value.
- The output types are `u64` and `u128` where a function is generic.

## Help

Report a problem or ask a question on [the issues page](https://github.com/ricemath/ricemath-sequences/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
