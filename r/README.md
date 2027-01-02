# sequences

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sequences/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sequences/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sequences/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sequences/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-sequences/blob/main/blood/README.md)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This package answers these questions, and many like them.

## Install

You need R 4.0 or later, a C compiler, GNU make and Rust (`cargo`). The package `testthat` is needed only to run the tests.
The package has no release on CRAN. Build it from a complete checkout. The R package links the C library in `capi/`, so first build that library with `cargo`, then install the R package. Run these commands in a shell, in this order, from an empty folder:

```sh
git clone https://github.com/ricemath/ricemath-sequences
cd ricemath-sequences
cargo build --release -p ricemath-sequences-capi
R CMD INSTALL r
```

`R CMD INSTALL r` finds the C library at `target/release/libricemath_sequences_capi.a`. To keep the library somewhere else, set `RICEMATH_CAPI_LIB` to its path before the last command, for example `RICEMATH_CAPI_LIB=/path/to/libricemath_sequences_capi.a R CMD INSTALL r`.

Then load it with `library(ricemathsequences)`.

## Quick start

```r
library(ricemathsequences)
binomial(12, 5)
is_prime(97)
primes_into(5)
```

```text
[1] "792"
[1] TRUE
[1] "2"  "3"  "5"  "7"  "11"
```

Whole-number answers are decimal strings, so no digit is lost. You can give a number as an R number or as a decimal string, such as `"20"`.

## Errors

When an input is not allowed, or the answer is too big, the function stops with an R error. The error has the class `ricemath_error`. You can catch it with `tryCatch`, and your session goes on. The error holds `kind`, `position` (which input), `field` and `reason`.

```r
library(ricemathsequences)
r <- tryCatch(fibonacci(-1), ricemath_error = function(e) conditionMessage(e))
```

Every refused input gives this error, for a negative number, a number with a fraction, `NA`, text and a vector of two numbers. The message names the input, for example `fibonacci: invalid_input (parameter 1), n: ...`.

An answer that is too big for the number type gives the kind `overflow`. A wrong input gives another kind, and the message names the input.

## Functions

Each function is called by the name below.

### `bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Call:** `bell(n)`

### `berlekamp_massey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Call:** `berlekamp_massey(seq, p)`

### `bernoulli`

**In plain words:** Tells you the n-th Bernoulli number as a fraction, for example `-3617/510`. Use it in sums of powers.

**Call:** `bernoulli(n)`

### `big_omega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Call:** `big_omega(n)`

### `binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Call:** `binomial(n, k)`

### `binomial_transform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Call:** `binomial_transform(a)`

### `catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Call:** `catalan(n)`

### `distinct_partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Call:** `distinct_partitions_into(count)`

### `divisor_count`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Call:** `divisor_count(n)`

### `divisor_sigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Call:** `divisor_sigma(k, n)`

### `double_factorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Call:** `double_factorial(n)`

### `euler_transform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Call:** `euler_transform(a)`

### `factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Call:** `factorial(n)`

### `fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Call:** `fibonacci(n)`

### `fibonacci_index`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Call:** `fibonacci_index(x)`

### `fibonacci_into`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Call:** `fibonacci_into(count)`

### `genocchi`

**In plain words:** Tells you the n-th Genocchi number. It is a whole number that can be negative.

**Call:** `genocchi(n)`

### `guess_linear_recurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Call:** `guess_linear_recurrence(seq)`

### `inverse_binomial_transform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Call:** `inverse_binomial_transform(a)`

### `inverse_euler_transform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Call:** `inverse_euler_transform(b)`

### `inverse_mobius_transform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Call:** `inverse_mobius_transform(a)`

### `is_prime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Call:** `is_prime(n)`

### `linear_recurrence_nth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Call:** `linear_recurrence_nth(coeffs, init, n)`

### `linear_recurrence_nth_mod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Call:** `linear_recurrence_nth_mod(coeffs, init, n, p)`

### `lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Call:** `lucas(n)`

### `mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Call:** `mobius(n)`

### `mobius_transform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Call:** `mobius_transform(a)`

### `motzkin`

**In plain words:** Tells you the n-th Motzkin number. It counts the ways to draw non-crossing chords between n points on a circle. Set `wide = FALSE` to check the result in 64 bits.

**Call:** `motzkin(n, wide = TRUE)`

### `next_prime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Call:** `next_prime(n)`

### `nth_prime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Call:** `nth_prime(n)`

### `omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Call:** `omega(n)`

### `partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Call:** `partitions_into(count)`

### `polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Call:** `polygonal(s, n)`

### `polygonal_index`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Call:** `polygonal_index(s, x)`

### `prev_prime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Call:** `prev_prime(n)`

### `primes_into`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Call:** `primes_into(count)`

### `pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Call:** `pyramidal(s, n)`

### `schroeder_large`

**In plain words:** Tells you the n-th large Schroeder number. It counts lattice paths with diagonal steps. Set `wide = FALSE` to check the result in 64 bits.

**Call:** `schroeder_large(n, wide = TRUE)`

### `schroeder_small`

**In plain words:** Tells you the n-th small Schroeder number. It is half of the large one for n above 0. Set `wide = FALSE` to check the result in 64 bits.

**Call:** `schroeder_small(n, wide = TRUE)`

### `stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Call:** `stirling1(n, k)`

### `radical`

**In plain words:** Tells you the product of the different primes that divide n. For 12 the answer is 6.

**Call:** `radical(n)`

### `stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Call:** `stirling2(n, k)`

### `subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Call:** `subfactorial(n)`

### `totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Call:** `totient(n)`


Not in this language: `is_prime_u128`, `factor`, `factor_u128`, `abc_quality`. See docs/language-coverage.md.

## Release notes

### Unreleased

The R package has no release as of 2026-12-17. It is not on CRAN.
See the [full release notes](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Source

The source folder is https://github.com/ricemath/ricemath-sequences/tree/main/r .

## Functions not offered yet

The C library has the Motzkin, Schroeder, zigzag, Bernoulli and Genocchi numbers and the prime count. This package does not wrap them yet, because each one needs a caller work buffer of wide integers. Use the C library for them. The functions are: `rm_sequences_motzkin`, `rm_sequences_motzkin_u128`, `rm_sequences_schroeder_large`, `rm_sequences_schroeder_large_u128`, `rm_sequences_schroeder_small`, `rm_sequences_schroeder_small_u128`, `rm_sequences_zigzag`, `rm_sequences_zigzag_u128`, `rm_sequences_zigzag_work_len`, `rm_sequences_bernoulli`, `rm_sequences_genocchi`, `rm_sequences_prime_count`, `rm_sequences_prime_count_work_len`.


### `zigzag`

**In plain words:** Tells you the n-th zigzag (Euler up/down) number. It counts the alternating permutations of n items. Set `wide = FALSE` to check the result in 64 bits.

**Call:** `zigzag(n, wide = TRUE)`

## Technical notes

### Tests

The gate installs the package over the C library and runs the testthat tests in `r/tests/testthat`. They replay the generated test data and compare exact results.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
