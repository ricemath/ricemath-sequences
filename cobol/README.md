# sequences for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sequences/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sequences/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sequences/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sequences/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-sequences/blob/main/blood/README.md)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type, you get an error and no number.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions in COBOL, with GnuCOBOL.

This page is for COBOL programmers who use GnuCOBOL 3 or later. A COBOL program calls the C library with `CALL`. The COBOL files in this folder give the record layouts and the codes for the calls.

## Install

You need GnuCOBOL 3 or later (the `cobc` program), a C compiler and the Rust tool `cargo`.

1. Build the C library from the source folder: `cargo build --release -p ricemath-sequences-capi`. This makes `target/release/libricemath_sequences_capi.a` (static) and `target/release/libricemath_sequences_capi.so` (shared).
2. Copy the folder `cobol/copy` next to your program. It has three copybooks: `RMSEQCOD.cpy` (the status kinds), `RMSEQDET.cpy` (the error record) and `RMSEQI128.cpy` (a 128-bit integer as two halves).
3. Build your program with the static library: `cobc -x -free -I cobol/copy prog.cob target/release/libricemath_sequences_capi.a -ldl -lpthread -lm -o prog`.
4. Or build it with the shared library: `cobc -x -free -I cobol/copy prog.cob -L target/release -lricemath_sequences_capi -Q -Wl,-rpath,$PWD/target/release -o prog`.

The script `cobol/build.sh` does both builds for the tests and the example of this folder.

## Quick start

This program calls three functions. Each call passes the number by value, then the place for the result and the place for the error record. The call returns a status in `RETURNING`.

```cobol
*> Example of cobol/README.md: Fibonacci, totient and an error status.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSEQDET.
01 N32                     USAGE BINARY-LONG UNSIGNED.
01 N64                     USAGE BINARY-DOUBLE UNSIGNED.
01 RESULT-U64              USAGE BINARY-DOUBLE UNSIGNED.
01 RC                      USAGE BINARY-LONG.
01 KIND                    USAGE BINARY-LONG.
01 SHOW-VALUE              PIC Z(19)9.
01 SHOW-RC                 PIC -(9)9.
01 SHOW-KIND               PIC -(9)9.
PROCEDURE DIVISION.
MAIN.
    MOVE 50 TO N32
    CALL "rm_sequences_fibonacci" USING BY VALUE N32
        BY REFERENCE RESULT-U64 RM-DETAIL RETURNING RC
    MOVE RC TO SHOW-RC
    MOVE RESULT-U64 TO SHOW-VALUE
    DISPLAY "fibonacci(50) status " FUNCTION TRIM(SHOW-RC)
        " value " FUNCTION TRIM(SHOW-VALUE)
    MOVE 36 TO N64
    CALL "rm_sequences_totient" USING BY VALUE N64
        BY REFERENCE RESULT-U64 RM-DETAIL RETURNING RC
    MOVE RC TO SHOW-RC
    MOVE RESULT-U64 TO SHOW-VALUE
    DISPLAY "totient(36) status " FUNCTION TRIM(SHOW-RC)
        " value " FUNCTION TRIM(SHOW-VALUE)
    MOVE 0 TO N64
    CALL "rm_sequences_totient" USING BY VALUE N64
        BY REFERENCE RESULT-U64 RM-DETAIL RETURNING RC
    CALL "rm_sequences_error_kind" USING BY VALUE RC RETURNING KIND
    MOVE RC TO SHOW-RC
    MOVE KIND TO SHOW-KIND
*>  The C library pads the field name with NUL bytes.
    INSPECT RM-D-FIELD REPLACING ALL LOW-VALUE BY SPACE
    DISPLAY "totient(0) status " FUNCTION TRIM(SHOW-RC)
        " kind " FUNCTION TRIM(SHOW-KIND)
        " field " FUNCTION TRIM(RM-D-FIELD)
    STOP RUN.
```

The same program is in `cobol/examples/example.cob`. It prints this:

<!-- expected output of cobol/examples/example.cob -->
```text
fibonacci(50) status 0 value 12586269025
totient(36) status 0 value 12
totient(0) status 257 kind 1 field n
```

## Types

Pass each number with the width of the C type.

- `u64` and `size_t`: `USAGE BINARY-DOUBLE UNSIGNED`.
- `u32`: `USAGE BINARY-LONG UNSIGNED`.
- `i32` (the status and the flags): `USAGE BINARY-LONG`.
- `i8`: `USAGE BINARY-CHAR SIGNED`.
- 128-bit integers: two 64-bit halves, the low half first, from the copybook `RMSEQI128.cpy`. A table of them is a table of this entry.
- A list of numbers: a table with `OCCURS`. Pass it `BY REFERENCE`, and pass its length `BY VALUE` as a `u64`.
- A number the function takes by value is passed `BY VALUE`. A result or a list is passed `BY REFERENCE`.

The library has no decimal numbers, so no `COMP-1` or `COMP-2` is needed for a call. The error record uses `COMP-2` for two fields.

## How to read an error

Every function returns a status. A status of 0 means success. Any other status is an error. Do not use the result then.

The status is a kind, plus 256 times the place of the bad input in the call (the first input is place 1). Call `rm_sequences_error_kind` to get the kind. The kinds are in `RMSEQCOD.cpy`:

- `RM-OK` (0): the call worked.
- `RM-INVALID-INPUT` (1): an input is not allowed. For example `n` is 0 where it must be 1 or more.
- `RM-OVERFLOW` (2): the answer does not fit in the number type.
- `RM-NO-VALUE` (3): the question has no answer.
- `RM-NULL-POINTER` (4): a place was missing.
- `RM-PANIC` (5) and `RM-UNKNOWN-ERROR` (6): an internal fault. The program goes on.

The error record `RM-DETAIL` (from `RMSEQDET.cpy`) tells more. `RM-D-FIELD` names the bad input, and `RM-D-REASON` says why, in plain text. A call with an error never stops your program.

## Functions

Each function below has the name `rm_sequences_` followed by the name in the title. The inputs and results are in the words of the other language pages.

### `bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Inputs:** `n`: the size of the set, a whole number. Values of 64 or more always overflow.

**Result:** The Bell number B(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It builds a triangle of sums, row by row, and reads the last entry.

Call: `CALL "rm_sequences_bell"`

### `berlekamp_massey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Inputs:** `seq`: the terms, each from 0 up to below `p`. `p`: a prime from 2 to `u64::MAX`. `out`: a buffer with at least as many places as `seq`. `work`: a scratch buffer of at least 2 times the length of `seq`, plus 2.

**Result:** The length L of the rule. The first L places of `out` hold its coefficients.

**It fails when:** `p` is not prime, a term is `p` or more, or a buffer is too short (invalid input).

**Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

Call: `CALL "rm_sequences_berlekamp_massey"`

### `big_omega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The number of prime factors with repeats.

**It fails when:** `n` is 0 (invalid input).

**Method:** It splits n into prime factors and adds the powers.

Call: `CALL "rm_sequences_big_omega"`

### `binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Inputs:** `n`: the number of things, 0 to `u64::MAX`. `k`: the number to pick, 0 to `u64::MAX`. When k is more than n, the answer is 0.

**Result:** The binomial coefficient C(n, k).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

Call: `CALL "rm_sequences_binomial"`

### `binomial_transform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Inputs:** `a`: the input terms, at most 128 whole numbers (`i128`). `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the transformed terms.

**It fails when:** `a` has more than 128 terms, `out` is shorter than `a`, or a value does not fit `i128`.

**Method:** It sums each term with its binomial weight, with checked arithmetic.

Call: `CALL "rm_sequences_binomial_transform"`

### `catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Inputs:** `n`: a whole number from 0 up. Values above 1000 always overflow.

**Result:** The Catalan number C(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It builds each term from the term before it with an exact division.

Call: `CALL "rm_sequences_catalan"`

### `distinct_partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Inputs:** `out`: a buffer that you give. Its length is the number of terms. At most 792 terms fit `u64`, and at most 2822 fit `u128`.

**Result:** `out[n]` holds q(n), the number of partitions of n into different parts.

**It fails when:** A term does not fit the output type.

**Method:** It adds each part size in turn, in reverse order, with exact sums.

Call: `CALL "rm_sequences_distinct_partitions_into"`

### `divisor_count`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The number of divisors of n.

**It fails when:** `n` is 0 (invalid input).

**Method:** It splits n into prime factors and multiplies the powers plus 1.

Call: `CALL "rm_sequences_divisor_count"`

### `divisor_sigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Inputs:** `k`: the power, 0 to `u32::MAX`. `n`: 1 to `u64::MAX`.

**Result:** The sum of d to the power k, over all divisors d of n.

**It fails when:** `n` is 0 (invalid input). Or the exact answer does not fit the output type (`u64` or `u128`).

**Method:** It splits n into prime factors and multiplies the sum for each prime.

Call: `CALL "rm_sequences_divisor_sigma"`

### `double_factorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Inputs:** `n`: a whole number from 0 up. 0!! is 1.

**Result:** n!!

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It multiplies every second number with checked arithmetic.

Call: `CALL "rm_sequences_double_factorial"`

### `euler_transform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Inputs:** `a`: the input terms, indexed from 1 (`a[0]` is the first term). `out`: a buffer at least as long as `a`. `work`: a scratch buffer at least as long as `a`.

**Result:** `out[0]` holds the first output term (index 1).

**It fails when:** `out` or `work` is shorter than `a` (invalid input), or a value does not fit `i128`.

**Method:** It builds the output with a sum over divisors and an exact division.

Call: `CALL "rm_sequences_euler_transform"`

### `factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Inputs:** `n`: a whole number from 0 up. 0! is 1. The last fit is 20! for `u64` and 34! for `u128`.

**Result:** n!

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

Call: `CALL "rm_sequences_factorial"`

### `fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Inputs:** `n`: the index, a whole number from 0 up. Counting starts at 0, so F(0) is 0 and F(1) is 1. The output type is `u64` (up to n = 93) or `u128` (up to n = 186).

**Result:** The Fibonacci number F(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

Call: `CALL "rm_sequences_fibonacci"`

### `fibonacci_into`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Inputs:** `out`: a buffer that you give. Its length is the number of terms. It can hold at most 94 terms for `u64` or 187 for `u128`.

**Result:** `out[i]` holds F(i) for each place i.

**It fails when:** A term does not fit the output type.

**Method:** It adds the two previous terms along the buffer.

Call: `CALL "rm_sequences_fibonacci_into"`

### `guess_linear_recurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Inputs:** `seq`: the terms (`i128`). `out`: a buffer with at least as many places as `seq`. `work`: a scratch buffer of at least 5 times the length of `seq`, plus 2.

**Result:** `Some(L)` when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of `out` hold the coefficients. It gives `None` when no such rule exists.

**It fails when:** `out` or `work` is too short (invalid input), or a step of the check does not fit `i128`.

**Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

Call: `CALL "rm_sequences_guess_linear_recurrence"`

### `inverse_binomial_transform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Inputs:** `a`: the input terms, at most 128 whole numbers (`i128`). `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the original terms.

**It fails when:** `a` has more than 128 terms, `out` is shorter than `a`, or a value does not fit `i128`.

**Method:** It sums each term with its binomial weight and an alternating sign.

Call: `CALL "rm_sequences_inverse_binomial_transform"`

### `inverse_euler_transform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Inputs:** `b`: the input terms, indexed from 1. `out`: a buffer at least as long as `b`. `work`: a scratch buffer at least as long as `b`.

**Result:** `out[0]` holds the first recovered term (index 1).

**It fails when:** `out` or `work` is shorter than `b` (invalid input), or a value does not fit `i128`.

**Method:** It solves for each term in turn with exact arithmetic.

Call: `CALL "rm_sequences_inverse_euler_transform"`

### `inverse_mobius_transform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Inputs:** `a`: the input terms, indexed from 1. `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the summed terms.

**It fails when:** `out` is shorter than `a` (invalid input), or a value does not fit `i128`.

**Method:** It adds the terms at every divisor of each place.

Call: `CALL "rm_sequences_inverse_mobius_transform"`

### `is_prime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Inputs:** `n`: any `u64` value. Numbers below 2 are not prime.

**Result:** `true` or `false`. The answer is exact for every `u64`.

**It fails when:** It never fails.

**Method:** It uses a fixed test that is correct for every `u64`.

Call: `CALL "rm_sequences_is_prime"`

### `linear_recurrence_nth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Inputs:** `coeffs`: the coefficients, at least 1, with the one for the previous term first. `init`: the first terms, as many as `coeffs`. `n`: the index, from 0. `work`: a scratch buffer at least as long as `coeffs`. It takes n steps, so a very large n is slow.

**Result:** The exact term a(n) as an `i128`.

**It fails when:** `coeffs` is empty, `init` has another length, `work` is too short, or a step does not fit `i128`.

**Method:** It runs the rule n times with checked arithmetic.

Call: `CALL "rm_sequences_linear_recurrence_nth"`

### `linear_recurrence_nth_mod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Inputs:** `coeffs`: the coefficients, each below `p`. `init`: the first terms, each below `p`, as many as `coeffs`. `n`: the index, from 0. `p`: the modulus, 2 or more. `work`: a scratch buffer of at least 4 times the length of `coeffs`.

**Result:** The term a(n) modulo `p`.

**It fails when:** `p` is less than 2, `coeffs` is empty or has a value of `p` or more, `init` has another length or a value of `p` or more, or `work` is too short.

**Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.


Call: `CALL "rm_sequences_linear_recurrence_nth_mod"`

### `lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Inputs:** `n`: the index, a whole number from 0 up. L(0) is 2 and L(1) is 1. The output type is `u64` or `u128`.

**Result:** The Lucas number L(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

Call: `CALL "rm_sequences_lucas"`

### `mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The Moebius value: -1, 0 or 1.

**It fails when:** `n` is 0 (invalid input).

**Method:** It splits n into prime factors and looks at their powers.

Call: `CALL "rm_sequences_mobius"`

### `mobius_transform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Inputs:** `a`: the input terms, indexed from 1 (`a[0]` is the first term). `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the transformed terms.

**It fails when:** `out` is shorter than `a` (invalid input), or a value does not fit `i128`.

**Method:** It sums each term with the Moebius value of the quotient.

Call: `CALL "rm_sequences_mobius_transform"`

### `next_prime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Inputs:** `n`: any `u64` value. The answer is above n, also when n is prime.

**Result:** The smallest prime above n.

**It fails when:** No larger prime fits `u64`. The largest `u64` prime is 18446744073709551557.

**Method:** It tests n+1, n+2 and so on until it finds a prime.

Call: `CALL "rm_sequences_next_prime"`

### `nth_prime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Inputs:** `n`: the place, 1 to `u32::MAX`.

**Result:** The n-th prime.

**It fails when:** `n` is 0 (invalid input), or the prime does not fit `u64`.

**Method:** It walks the primes in order and counts them.

Call: `CALL "rm_sequences_nth_prime"`

### `omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The number of different prime factors.

**It fails when:** `n` is 0 (invalid input).

**Method:** It splits n into prime factors and counts them once each.

Call: `CALL "rm_sequences_omega"`

### `partitions_into`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Inputs:** `out`: a buffer that you give. Its length is the number of terms, so the largest n is length minus 1. At most 417 terms fit `u64`, and at most 1459 fit `u128`.

**Result:** `out[n]` holds p(n), the number of partitions of n.

**It fails when:** A term does not fit the output type.

**Method:** It adds each part size in turn, with exact sums.

Call: `CALL "rm_sequences_partitions_into"`

### `polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Inputs:** `s`: the number of sides, 3 to `u32::MAX`. `n`: the index, 0 to `u64::MAX`.

**Result:** The n-th s-gonal number.

**It fails when:** `s` is less than 3 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

**Method:** It uses the closed formula for the sum of an arithmetic series.

Call: `CALL "rm_sequences_polygonal"`

### `polygonal_index`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Inputs:** `s`: the number of sides, 3 to `u32::MAX`. `x`: the number to test, 0 to `u64::MAX`.

**Result:** `Some(n)` when x is the n-th s-gonal number, and `None` otherwise.

**It fails when:** `s` is less than 3 (invalid input).

**Method:** It solves the polygon formula for n and checks the answer.

Call: `CALL "rm_sequences_polygonal_index"`

### `prev_prime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Inputs:** `n`: a `u64` value of at least 3.

**Result:** The largest prime below n.

**It fails when:** `n` is 2 or less, because no prime exists below 2 (no value).

**Method:** It tests n-1, n-2 and so on down until it finds a prime.

Call: `CALL "rm_sequences_prev_prime"`

### `primes_into`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Inputs:** `out`: a buffer that you give. Its length is the number of primes, not a limit on their size.

**Result:** `out[i]` holds the (i+1)-th prime, so `out[0]` is 2.

**It fails when:** It never fails.

**Method:** It walks the primes in order with a prime test.

Call: `CALL "rm_sequences_primes_into"`

### `pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Inputs:** `s`: the number of sides, 3 to `u32::MAX`. `n`: the number of layers, 0 to `u64::MAX`. Zero layers give 0.

**Result:** The s-gonal pyramidal number.

**It fails when:** `s` is less than 3 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

**Method:** It sums the polygon layers with an exact formula.

Call: `CALL "rm_sequences_pyramidal"`

### `stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Inputs:** `n`: the number of things, 0 to 65535. `k`: the number of cycles, a whole number. When k is more than n, the answer is 0.

**Result:** The unsigned Stirling number of the first kind c(n, k).

**It fails when:** `n` is more than 65535 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

**Method:** It updates a narrow band of values with an exact sum for each cycle.

Call: `CALL "rm_sequences_stirling1"`

### `stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Inputs:** `n`: the number of things, 0 to 65535. `k`: the number of groups, a whole number. When k is more than n, the answer is 0.

**Result:** The Stirling number of the second kind S(n, k).

**It fails when:** `n` is more than 65535 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

**Method:** It updates a narrow band of values with an exact sum for each group.

Call: `CALL "rm_sequences_stirling2"`

### `subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Inputs:** `n`: a whole number from 0 to `u32::MAX`.

**Result:** The subfactorial !n.

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

**Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

Call: `CALL "rm_sequences_subfactorial"`

### `totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Inputs:** `n`: 1 to `u64::MAX`. totient(1) is 1.

**Result:** Euler's totient of n.

**It fails when:** `n` is 0 (invalid input).

**Method:** It splits n into prime factors and applies the product formula.

Call: `CALL "rm_sequences_totient"`

### `version`

**In plain words:** Tells you the version of the library as text. Use it to check which build your program loads.

**Inputs:** None.

**Result:** A pointer to a static text that ends with a zero byte, for example `0.1.0`. Do not free it. Declare `01 PTR-VERSION USAGE POINTER.` and `01 VERSION-TEXT PIC X(32) BASED.`, then `SET ADDRESS OF VERSION-TEXT TO PTR-VERSION`.

**It fails when:** It never fails.

**Method:** It returns the version of the core crate, fixed at build time. The test `cobol/tests/test_arrays.cob` checks that the first character is a digit.

Call: `CALL "rm_sequences_version" RETURNING PTR-VERSION`


Not in this language: fibonacci_index

`fibonacci_index` takes a 128-bit integer by value. GnuCOBOL cannot pass a 128-bit value by value, so it cannot call this function. Use `fibonacci` in a loop instead. No function of the library takes a callback or a decimal number, so no other function is left out.

Not in this language: `rm_sequences_is_prime_u128`, `rm_sequences_factor`, `rm_sequences_factor_u128`, `rm_sequences_radical`, `rm_sequences_abc_quality`.

`rm_sequences_is_prime_u128` and `rm_sequences_factor_u128` take a 128-bit integer by value, which GnuCOBOL cannot pass. `rm_sequences_radical` and `rm_sequences_abc_quality` and `rm_sequences_factor` are not offered in this language yet.

## Release notes

### Unreleased

The first COBOL page. It gives the copybooks, the build script and the tests for GnuCOBOL 3 or later.
See the [full release notes](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Source

The source folder is [cobol](https://github.com/ricemath/ricemath-sequences/tree/main/cobol).

## Named numbers

The C functions below are called directly. No wrapper is written. Copy `RMSEQU128.cpy` under a table entry for a work table of unsigned 128-bit entries (two 64-bit halves, low half first). `RMSEQI128.cpy` is the form for a signed 128-bit result. The test program `cobol/tests/test_named.cob` replays `tests/generated/named_numbers.tsv` and gives one bad input for each kind of call.

- `rm_sequences_motzkin`, `rm_sequences_schroeder_large`, `rm_sequences_schroeder_small`: `CALL ... USING BY VALUE n BY REFERENCE out-u64 BY REFERENCE RM-DETAIL`. The `_u128` forms (`rm_sequences_motzkin_u128`, `rm_sequences_schroeder_large_u128`, `rm_sequences_schroeder_small_u128`) take a 128-bit result in two halves.
- `rm_sequences_zigzag_work_len`: gives the number of entries of the work table for `n` (2 times n+1).
- `rm_sequences_zigzag`, `rm_sequences_zigzag_u128`, `rm_sequences_genocchi`: give `n`, the work table, the length of the work table (BY VALUE, 64 bits) and the result.
- `rm_sequences_bernoulli`: as `rm_sequences_genocchi`, with a numerator (signed, two halves) and a denominator (unsigned, two halves).

A result that does not fit gives the status kind 2 (`RM-OVERFLOW`). A work table that is too short gives kind 1 (`RM-INVALID-INPUT`).

## Functions not offered yet

The C library has the prime count: `rm_sequences_prime_count` and `rm_sequences_prime_count_work_len`. A program can call them in the same way, with a work table of unsigned 64-bit entries. This page has no test program for them.

## Functions with no COBOL call

- `rm_sequences_fibonacci_index` takes a 128-bit integer by value. A COBOL `CALL` cannot pass that: use the C library.
- `rm_sequences_error_kind_name` returns a pointer to a C text. Read the kind with `rm_sequences_error_kind` instead.

## Technical notes

The tests in `cobol/tests` replay the scalar cases of the generated test data and compare exact values and error kinds. They also call the list functions and compare them with other results of the C library. The gate runs them over the static and the shared library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
