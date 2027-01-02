# sequences for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sequences/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sequences/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sequences/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sequences/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-sequences/blob/main/blood/README.md)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds. If an answer is too big for its number type, you get an error and not a wrong number.

The PHP package `ricemath/sequences` calls the C library of this project with the FFI extension of PHP. It needs PHP 8.2 or later and the extension `ffi`. It has no other dependency. It works on PHP 8.2 to 8.5 with `error_reporting(E_ALL)` and prints no message.

## Install

The package is not on Packagist. Copy the `php/` folder of the source and build the C library with cargo. Then use a Composer path repository.

```sh
git clone https://github.com/ricemath/ricemath-sequences
cd ricemath-sequences
cargo build --release -p ricemath-sequences-capi
mkdir -p php/lib
cp target/release/libricemath_sequences_capi.so php/lib/
```

In the `composer.json` of your program, add the folder as a path repository and ask for the package:

```json
{
    "repositories": [{"type": "path", "url": "/path/to/ricemath-sequences/php"}],
    "require": {"ricemath/sequences": "*"}
}
```

A program that does not use Composer can load the classes with `require '/path/to/ricemath-sequences/php/src/autoload.php';`.

The package looks for the C library in this order:

1. The environment variable `RICEMATH_SEQUENCES_LIB`, the path of the file.
2. The folder `php/lib/` of the package.
3. The system search path of your system.

The file is `libricemath_sequences_capi.so` on Linux, `libricemath_sequences_capi.dylib` on macOS and `ricemath_sequences_capi.dll` on Windows. If none works, the error has the kind `LIBRARY_UNAVAILABLE` and names each place that was tried.

## FFI in a web server

PHP lets a command-line program use FFI when `ffi.enable` is `preload` (the default) or `1`. A web server (PHP-FPM or Apache) accepts FFI only from a preloaded file when `ffi.enable` is `preload`. You have two ways:

1. Set `ffi.enable=1` in `php.ini` for the pool. This is simple. Do it only when no other code on the pool is untrusted.
2. Keep `ffi.enable=preload`, and preload the package with `opcache.preload=/path/to/preload.php`. In that file, call `RiceMath\Sequences\Library::ffi();` after you load the classes. The file runs when the server starts, and the library stays loaded for each request.

Set `RICEMATH_SEQUENCES_LIB` in the environment of the server, or put the library in `php/lib/`.

## Example

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\Sequences\Sequences;
use RiceMath\Sequences\SequencesException;

echo 'Ways to pick 5 of 12: ', Sequences::binomial(12, 5), "\n";
echo 'The 50th Fibonacci number: ', Sequences::fibonacci(50), "\n";
echo 'Is 1000003 prime? ', Sequences::isPrime(1000003) ? 'yes' : 'no', "\n";
echo 'First primes: ', implode(', ', Sequences::primesInto(8)), "\n";
echo 'Binomial transform: ', implode(', ', Sequences::binomialTransform([1, 1, 1, 1])), "\n";
echo 'Bernoulli number B(12): ', Sequences::bernoulli(12), "\n";
echo 'The 25th Fibonacci number, as text: ', Sequences::fibonacci('25'), "\n";
try {
    Sequences::factorial(40);
} catch (SequencesException $e) {
    echo 'Error kind: ', $e->kind->label(), "\n";
    echo 'Message: ', $e->getMessage(), "\n";
}
```

Output:

```text
Ways to pick 5 of 12: 792
The 50th Fibonacci number: 12586269025
Is 1000003 prime? yes
First primes: 2, 3, 5, 7, 11, 13, 17, 19
Binomial transform: 1, 2, 4, 8
Bernoulli number B(12): -691/2730
The 25th Fibonacci number, as text: 75025
Error kind: OVERFLOW
Message: OVERFLOW: the term does not fit the output type
```

## Numbers

PHP has one integer type, a signed 64-bit `int`. The package keeps the results exact:

- A 64-bit result (`u64`) is an `int` when it is at most `PHP_INT_MAX`. Above that it is a string of decimal digits, for example `"18446744073709551615"`.
- A 128-bit result is always a string of decimal digits, because PHP has no 128-bit type.
- An argument of a 64-bit or 128-bit number is an `int` or a string of decimal digits. A negative number is invalid where this page says positive or unsigned.
- A 32-bit argument (`u32`) is an `int` from 0 to 4294967295.
- A list of numbers is an `array` of `int` or string values. A list result is a `list`.
- The type of a result in the table shows the unit: a count, an index or a number as text. The only result with a decimal point is `abcQuality`, a `float` that has no unit.

Some functions take buffer sizes (`$outLen`, `$workLen`). The short form picks the sizes that the function needs.

## How to read an error

Every error is a `RiceMath\Sequences\SequencesException`. It extends `RuntimeException`. The property `kind` is an `ErrorKind` (an enum): `InvalidInput`, `Overflow`, `NoValue`, `NullPointer`, `Panic`, `UnknownError` or `LibraryUnavailable`. `$e->kind->label()` gives the name in capital letters, for example `OVERFLOW`. The other properties are `position` (the place of the bad argument, counted from 1, or 0), `field` and `reason` (text), and `expected`, `found`, `index`, `expectedValue` and `foundValue`. Each of the last five is `null` when the library gives no value for it.

```php
try {
    Sequences::totient(0);
} catch (SequencesException $e) {
    // $e->kind is ErrorKind::InvalidInput, $e->field is "n", $e->position is 1
}
```

The package checks an argument before the call. A number that does not fit its type has the kind `InvalidInput` and the name of the argument in `field`.

## Results with a standard deviation

This library has no function with a standard deviation, a note or an uncertain result. Each result is exact, and the table below has no such form. A result is never a mean with a spread.

## Functions

Not in this language: `error_kind` and `error_kind_name`. They turn a status code into a kind or a name. The package does this inside `SequencesException` and `ErrorKind`, so a status code never reaches your program. A callback is not used by any function of the library, so no method takes one.

`version` returns the version text of the core library. Call `Sequences::version()`.

Each function is a static method of `RiceMath\Sequences\Sequences`. The table has one line for each function. The functions that give a list into a buffer in the C library (`bulk` calls such as `primesInto`) take a count and return the list. No function of this library has a `float` or an uncertain form.

| Function | PHP call | Inputs | Result |
| --- | --- | --- | --- |
| `fibonacci` | `Sequences::fibonacci(int|string $n): int|string` | n: an index | a Fibonacci number |
| `lucas` | `Sequences::lucas(int|string $n): int|string` | n: an index | a Lucas number |
| `fibonacci_into` | `Sequences::fibonacciInto(int $count): array` | count: a number of terms | a list of Fibonacci numbers |
| `fibonacci_index` | `Sequences::fibonacciIndex(int|string $x): ?int` | x: a number (up to 128 bits) | an index, or null |
| `binomial` | `Sequences::binomial(int|string $n, int|string $k): int|string` | n, k: whole numbers | a count of choices |
| `catalan` | `Sequences::catalan(int|string $n): int|string` | n: an index | a count |
| `motzkin` | `Sequences::motzkin(int|string $n): int|string` | n: an index | a count (64 bits) |
| `schroeder_large` | `Sequences::schroederLarge(int|string $n): int|string` | n: an index | a count (64 bits) |
| `schroeder_small` | `Sequences::schroederSmall(int|string $n): int|string` | n: an index | a count (64 bits) |
| `zigzag_work_len` | `Sequences::zigzagWorkLen(int|string $n): int` | n: an index | a number of entries |
| `zigzag` | `Sequences::zigzag(int|string $n): int|string` | n: an index | a count (64 bits) |
| `bernoulli` | `Sequences::bernoulli(int|string $n): Fraction` | n: an index | a fraction (numerator, denominator as text) |
| `genocchi` | `Sequences::genocchi(int|string $n): string` | n: an index | a signed number as text (128 bits) |
| `prime_count_work_len` | `Sequences::primeCountWorkLen(int|string $x): int` | x: a whole number | a number of entries |
| `prime_count` | `Sequences::primeCount(int|string $x): int|string` | x: a whole number | a count of primes |
| `bell` | `Sequences::bell(int|string $n): int|string` | n: an index | a count of partitions of a set |
| `stirling2` | `Sequences::stirling2(int|string $n, int|string $k): int|string` | n, k: whole numbers | a count |
| `stirling1` | `Sequences::stirling1(int|string $n, int|string $k): int|string` | n, k: whole numbers | a count |
| `factorial` | `Sequences::factorial(int|string $n): int|string` | n: a whole number | a product |
| `double_factorial` | `Sequences::doubleFactorial(int|string $n): int|string` | n: a whole number | a product |
| `subfactorial` | `Sequences::subfactorial(int|string $n): int|string` | n: a whole number | a count of derangements |
| `polygonal` | `Sequences::polygonal(int|string $s, int|string $n): int|string` | s: the number of sides, n: an index | a count of points |
| `pyramidal` | `Sequences::pyramidal(int|string $s, int|string $n): int|string` | s: the number of sides, n: an index | a count of points |
| `polygonal_index` | `Sequences::polygonalIndex(int|string $s, int|string $x): int|string|null` | s: the number of sides, x: a number | an index, or null |
| `partitions_into` | `Sequences::partitionsInto(int $count): array` | count: a number of terms | a list of counts |
| `distinct_partitions_into` | `Sequences::distinctPartitionsInto(int $count): array` | count: a number of terms | a list of counts |
| `is_prime` | `Sequences::isPrime(int|string $n): bool` | n: a whole number | true or false |
| `next_prime` | `Sequences::nextPrime(int|string $n): int|string` | n: a whole number | a prime |
| `prev_prime` | `Sequences::prevPrime(int|string $n): int|string` | n: a whole number | a prime |
| `primes_into` | `Sequences::primesInto(int $count): array` | count: a number of terms | a list of primes |
| `nth_prime` | `Sequences::nthPrime(int|string $n): int|string` | n: a place, counted from 1 | a prime |
| `is_prime_u128` | `Sequences::isPrimeU128(int|string $n): string` | n: a number (up to 128 bits) | composite, prime or probable prime |
| `factor` | `Sequences::factor(int|string $n): array` | n: a positive whole number | a list of Factor (prime, exponent) |
| `factor_u128` | `Sequences::factorU128(int|string $n, int|string $maxSteps = 1000000): Factorization` | n: a positive number (up to 128 bits), maxSteps: a count of steps | a Factorization (factors and rest) |
| `radical` | `Sequences::radical(int|string $n): int|string` | n: a positive whole number | a whole number |
| `abc_quality` | `Sequences::abcQuality(int|string $a, int|string $b, int|string $c): float` | a, b, c: positive whole numbers | a ratio of logarithms (no unit) |
| `totient` | `Sequences::totient(int|string $n): int|string` | n: a positive whole number | a count (whole number) |
| `mobius` | `Sequences::mobius(int|string $n): int` | n: a positive whole number | -1, 0 or 1 |
| `divisor_count` | `Sequences::divisorCount(int|string $n): int|string` | n: a positive whole number | a count |
| `divisor_sigma` | `Sequences::divisorSigma(int|string $k, int|string $n): int|string` | k: a power, n: a positive whole number | a sum of divisors to the power k |
| `omega` | `Sequences::omega(int|string $n): int` | n: a positive whole number | a count |
| `big_omega` | `Sequences::bigOmega(int|string $n): int` | n: a positive whole number | a count |
| `binomial_transform` | `Sequences::binomialTransform(array<int, int|string> $a, ?int $outLen = null): array` | a: a list of whole numbers | a list of numbers as text |
| `inverse_binomial_transform` | `Sequences::inverseBinomialTransform(array<int, int|string> $a, ?int $outLen = null): array` | a: a list of whole numbers | a list of numbers as text |
| `mobius_transform` | `Sequences::mobiusTransform(array<int, int|string> $a, ?int $outLen = null): array` | a: a list of whole numbers | a list of numbers as text |
| `inverse_mobius_transform` | `Sequences::inverseMobiusTransform(array<int, int|string> $a, ?int $outLen = null): array` | a: a list of whole numbers | a list of numbers as text |
| `euler_transform` | `Sequences::eulerTransform(array<int, int|string> $a, ?int $outLen = null, ?int $workLen = null): array` | a: a list of whole numbers | a list of numbers as text |
| `inverse_euler_transform` | `Sequences::inverseEulerTransform(array<int, int|string> $a, ?int $outLen = null, ?int $workLen = null): array` | a: a list of whole numbers | a list of numbers as text |
| `berlekamp_massey` | `Sequences::berlekampMassey(array<int, int|string> $seq, int|string $p, ?int $outLen = null, ?int $workLen = null): array` | seq: a list of residues, p: a prime | a list of coefficients |
| `guess_linear_recurrence` | `Sequences::guessLinearRecurrence(array<int, int|string> $seq, ?int $outLen = null, ?int $workLen = null): ?array` | seq: a list of whole numbers | a list of coefficients, or null |
| `linear_recurrence_nth` | `Sequences::linearRecurrenceNth(array<int, int|string> $coeffs, array<int, int|string> $init, int|string $n, ?int $workLen = null): string` | coeffs, init: lists of whole numbers, n: an index | a number as text |
| `linear_recurrence_nth_mod` | `Sequences::linearRecurrenceNthMod(array<int, int|string> $coeffs, array<int, int|string> $init, int|string $n, int|string $p, ?int $workLen = null): int|string` | coeffs, init: lists, n: an index, p: the modulus | a residue |

### `fibonacci`

**PHP:** `fibonacci(int|string $n): int|string`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Inputs:** `n`: the index, a whole number from 0 up. Counting starts at 0, so F(0) is 0 and F(1) is 1. The output type is `u64` (up to n = 93) or `u128` (up to n = 186).

**Result:** The Fibonacci number F(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `lucas`

**PHP:** `lucas(int|string $n): int|string`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Inputs:** `n`: the index, a whole number from 0 up. L(0) is 2 and L(1) is 1. The output type is `u64` or `u128`.

**Result:** The Lucas number L(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `fibonacciInto`

**PHP:** `fibonacciInto(int $count): array`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Inputs:** `out`: a buffer that you give. Its length is the number of terms. It can hold at most 94 terms for `u64` or 187 for `u128`.

**Result:** `out[i]` holds F(i) for each place i.

**It fails when:** A term does not fit the output type.

### `fibonacciIndex`

**PHP:** `fibonacciIndex(int|string $x): ?int`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Inputs:** `x`: any `u128` value, 0 or more.

**Result:** `Some(n)` when x is the Fibonacci number F(n), and `None` otherwise.

**It fails when:** It never fails.

### `binomial`

**PHP:** `binomial(int|string $n, int|string $k): int|string`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Inputs:** `n`: the number of things, 0 to `u64::MAX`. `k`: the number to pick, 0 to `u64::MAX`. When k is more than n, the answer is 0.

**Result:** The binomial coefficient C(n, k).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `catalan`

**PHP:** `catalan(int|string $n): int|string`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Inputs:** `n`: a whole number from 0 up. Values above 1000 always overflow.

**Result:** The Catalan number C(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `motzkin`

**PHP:** `motzkin(int|string $n): int|string`

**In plain words:** Tells you the n-th Motzkin number. It counts the paths of length n that go up, level or down and return to the start without going below it.

**Inputs:** `n`: a whole number from 0 up (a count of steps). No unit.

**Result:** The Motzkin number: 1, 1, 2, 4, 9, 21, 51, 127, 323, 835.

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `schroederLarge`

**PHP:** `schroederLarge(int|string $n): int|string`

**In plain words:** Tells you the n-th large Schroeder number. It counts the paths from (0,0) to (n,n) with east, north and diagonal steps that stay on or below the diagonal.

**Inputs:** `n`: a whole number from 0 up. No unit.

**Result:** The large Schroeder number: 1, 2, 6, 22, 90, 394, 1806, 8558.

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `schroederSmall`

**PHP:** `schroederSmall(int|string $n): int|string`

**In plain words:** Tells you the n-th small Schroeder number. It is half of the large one for n of 1 or more, and 1 for n = 0.

**Inputs:** `n`: a whole number from 0 up. No unit.

**Result:** The small Schroeder number: 1, 1, 3, 11, 45, 197.

**It fails when:** The exact answer, or a term of the sum, does not fit the output type (`u64` or `u128`).

### `zigzagWorkLen`

**PHP:** `zigzagWorkLen(int|string $n): int`

**In plain words:** Tells you how much work memory `zigzag`, `bernoulli` and `genocchi` need for the index n.

**Inputs:** `n`: a whole number from 0 up. The unit is entries, not bytes.

**Result:** The length 2 (n + 1), saturating at the largest `usize`.

**It fails when:** It does not fail.

### `zigzag`

**PHP:** `zigzag(int|string $n): int|string`

**In plain words:** Tells you the n-th Euler zigzag number. It counts the permutations of n things that alternate up and down.

**Inputs:** `n`: a whole number from 0 up. `work`: a slice of `u128` with at least `zigzag_work_len(n)` entries; the call overwrites it.

**Result:** The zigzag number: 1, 1, 1, 2, 5, 16, 61, 272, 1385, 7936, 50521.

**It fails when:** The exact answer does not fit the output type, or `work` is too short (`InvalidInput` named work).

### `bernoulli`

**PHP:** `bernoulli(int|string $n): Fraction`

**In plain words:** Tells you the n-th Bernoulli number as a reduced fraction. It has B_1 = -1/2.

**Inputs:** `n`: a whole number from 0 up; values of 64 or more overflow. `work`: as for `zigzag`.

**Result:** A pair: a signed numerator and a positive denominator. For odd n of 3 or more it is 0/1.

**It fails when:** `n * zigzag(n-1)` or the denominator does not fit `u128` (`Overflow`), or `work` is too short (`InvalidInput` named work).

### `genocchi`

**PHP:** `genocchi(int|string $n): string`

**In plain words:** Tells you the n-th Genocchi number, 2 (1 - 2^n) B_n. It is always a whole number.

**Inputs:** `n`: a whole number from 0 up. `work`: as for `zigzag`.

**Result:** The Genocchi number (signed, `i128`): 1, -1, 0, 1, 0, -3, 0, 17, 0, -155 for n = 1 to 10; G_0 = 0.

**It fails when:** `n * zigzag(n-1)` does not fit `u128` (`Overflow`), or `work` is too short (`InvalidInput` named work).

### `primeCountWorkLen`

**PHP:** `primeCountWorkLen(int|string $x): int`

**In plain words:** Tells you how much work memory `prime_count` needs for x.

**Inputs:** `x`: a whole number from 0 up. The unit is entries, not bytes.

**Result:** The length 2 (floor(sqrt(x)) + 1), saturating at the largest `usize`.

**It fails when:** It does not fail.

### `primeCount`

**PHP:** `primeCount(int|string $x): int|string`

**In plain words:** Tells you how many primes are at most x.

**Inputs:** `x`: a whole number from 0 up, tested to 10^10. `work`: a slice of `u64` with at least `prime_count_work_len(x)` entries; the call overwrites it (not needed for x below 2).

**Result:** The count of primes up to x.

**It fails when:** `work` is too short (`InvalidInput` named work).

### `bell`

**PHP:** `bell(int|string $n): int|string`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Inputs:** `n`: the size of the set, a whole number. Values of 64 or more always overflow.

**Result:** The Bell number B(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `stirling2`

**PHP:** `stirling2(int|string $n, int|string $k): int|string`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Inputs:** `n`: the number of things, 0 to 65535. `k`: the number of groups, a whole number. When k is more than n, the answer is 0.

**Result:** The Stirling number of the second kind S(n, k).

**It fails when:** `n` is more than 65535 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

### `stirling1`

**PHP:** `stirling1(int|string $n, int|string $k): int|string`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Inputs:** `n`: the number of things, 0 to 65535. `k`: the number of cycles, a whole number. When k is more than n, the answer is 0.

**Result:** The unsigned Stirling number of the first kind c(n, k).

**It fails when:** `n` is more than 65535 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

### `factorial`

**PHP:** `factorial(int|string $n): int|string`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Inputs:** `n`: a whole number from 0 up. 0! is 1. The last fit is 20! for `u64` and 34! for `u128`.

**Result:** n!

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `doubleFactorial`

**PHP:** `doubleFactorial(int|string $n): int|string`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Inputs:** `n`: a whole number from 0 up. 0!! is 1.

**Result:** n!!

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `subfactorial`

**PHP:** `subfactorial(int|string $n): int|string`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Inputs:** `n`: a whole number from 0 to `u32::MAX`.

**Result:** The subfactorial !n.

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `polygonal`

**PHP:** `polygonal(int|string $s, int|string $n): int|string`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Inputs:** `s`: the number of sides, 3 to `u32::MAX`. `n`: the index, 0 to `u64::MAX`.

**Result:** The n-th s-gonal number.

**It fails when:** `s` is less than 3 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

### `pyramidal`

**PHP:** `pyramidal(int|string $s, int|string $n): int|string`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Inputs:** `s`: the number of sides, 3 to `u32::MAX`. `n`: the number of layers, 0 to `u64::MAX`. Zero layers give 0.

**Result:** The s-gonal pyramidal number.

**It fails when:** `s` is less than 3 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

### `polygonalIndex`

**PHP:** `polygonalIndex(int|string $s, int|string $x): int|string|null`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Inputs:** `s`: the number of sides, 3 to `u32::MAX`. `x`: the number to test, 0 to `u64::MAX`.

**Result:** `Some(n)` when x is the n-th s-gonal number, and `None` otherwise.

**It fails when:** `s` is less than 3 (invalid input).

### `partitionsInto`

**PHP:** `partitionsInto(int $count): array`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Inputs:** `out`: a buffer that you give. Its length is the number of terms, so the largest n is length minus 1. At most 417 terms fit `u64`, and at most 1459 fit `u128`.

**Result:** `out[n]` holds p(n), the number of partitions of n.

**It fails when:** A term does not fit the output type.

### `distinctPartitionsInto`

**PHP:** `distinctPartitionsInto(int $count): array`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Inputs:** `out`: a buffer that you give. Its length is the number of terms. At most 792 terms fit `u64`, and at most 2822 fit `u128`.

**Result:** `out[n]` holds q(n), the number of partitions of n into different parts.

**It fails when:** A term does not fit the output type.

### `isPrime`

**PHP:** `isPrime(int|string $n): bool`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Inputs:** `n`: any `u64` value. Numbers below 2 are not prime.

**Result:** `true` or `false`. The answer is exact for every `u64`.

**It fails when:** It never fails.

### `nextPrime`

**PHP:** `nextPrime(int|string $n): int|string`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Inputs:** `n`: any `u64` value. The answer is above n, also when n is prime.

**Result:** The smallest prime above n.

**It fails when:** No larger prime fits `u64`. The largest `u64` prime is 18446744073709551557.

### `prevPrime`

**PHP:** `prevPrime(int|string $n): int|string`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Inputs:** `n`: a `u64` value of at least 3.

**Result:** The largest prime below n.

**It fails when:** `n` is 2 or less, because no prime exists below 2 (no value).

### `primesInto`

**PHP:** `primesInto(int $count): array`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Inputs:** `out`: a buffer that you give. Its length is a count of primes, not a limit on their size. An empty buffer is accepted.

**Result:** `out[i]` holds the (i+1)-th prime, so `out[0]` is 2. A buffer of length 4 gives `[2, 3, 5, 7]`.

**It fails when:** It never fails.

### `nthPrime`

**PHP:** `nthPrime(int|string $n): int|string`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Inputs:** `n`: the place, 1 to `u32::MAX`.

**Result:** The n-th prime.

**It fails when:** `n` is 0 (invalid input), or the prime does not fit `u64`.

### `isPrimeU128`

**PHP:** `isPrimeU128(int|string $n): string`

**In plain words:** Tells you if a number up to 128 bits is prime. Use it for numbers above 64 bits.

**Inputs:** `n`: Number to test. Limits: any `u128`.

**Result:** Unit: none (dimensionless). `Composite` and `Prime` are exact. `ProbablePrime` means that the number passed the Baillie-PSW test; no composite that passes is known, but there is no proof.

**It fails when:** It never fails.

### `factor`

**PHP:** `factor(int|string $n): array`

**In plain words:** Gives the prime factors of a number with their exponents. Use it to see what a number is made of.

**Inputs:** `n`: Number to split. Limits: 1 to `u64::MAX`.; `out`: Receives the pairs (prime, exponent). Limits: 15 entries are always enough.

**Result:** Unit: none (count). The number of pairs written, in rising prime order; 1 gives 0.

**It fails when:** `n` is 0, or `out` is too short.

### `factorU128`

**PHP:** `factorU128(int|string $n, int|string $maxSteps = 1000000): Factorization`

**In plain words:** Splits a number up to 128 bits into primes within a step limit. Use it for large numbers when a part may stay unsplit.

**Inputs:** `n`: Number to split. Limits: 1 to `u128::MAX`.; `max_steps`: Limit of the steps of the rho method. Limits: any `u64`.; `out`: Receives the pairs (prime, exponent). Limits: 26 entries are always enough.

**Result:** Unit: none. The count of pairs written and the part `rest` that is not split (1 when complete). Factors above 2^64 are probable primes.

**It fails when:** `n` is 0, or `out` is too short.

### `radical`

**PHP:** `radical(int|string $n): int|string`

**In plain words:** Gives the product of the different primes of a number. Use it in the abc conjecture and in number theory.

**Inputs:** `n`: The number n. Limits: 1 to `u64::MAX`.

**Result:** Unit: none (dimensionless). The product of the different primes of n.

**It fails when:** `n` is 0.

### `abcQuality`

**PHP:** `abcQuality(int|string $a, int|string $b, int|string $c): float`

**In plain words:** Rates a triple a + b = c by how small its radical is. Use it to find good abc triples.

**Inputs:** `a`: First part. Limits: 1 or more, coprime to b.; `b`: Second part. Limits: 1 or more.; `c`: The sum. Limits: must equal a + b.

**Result:** Unit: none (dimensionless). ln c / (ln rad a + ln rad b + ln rad c), within a few ulp.

**It fails when:** A part is 0, the parts share a factor, a + b is not c, or a + b does not fit `u64`.

### `totient`

**PHP:** `totient(int|string $n): int|string`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Inputs:** `n`: 1 to `u64::MAX`. totient(1) is 1.

**Result:** Euler's totient of n.

**It fails when:** `n` is 0 (invalid input).

### `mobius`

**PHP:** `mobius(int|string $n): int`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The Moebius value: -1, 0 or 1.

**It fails when:** `n` is 0 (invalid input).

### `divisorCount`

**PHP:** `divisorCount(int|string $n): int|string`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The number of divisors of n.

**It fails when:** `n` is 0 (invalid input).

### `divisorSigma`

**PHP:** `divisorSigma(int|string $k, int|string $n): int|string`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Inputs:** `k`: the power, 0 to `u32::MAX`. `n`: 1 to `u64::MAX`.

**Result:** The sum of d to the power k, over all divisors d of n.

**It fails when:** `n` is 0 (invalid input). Or the exact answer does not fit the output type (`u64` or `u128`).

### `omega`

**PHP:** `omega(int|string $n): int`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The number of different prime factors.

**It fails when:** `n` is 0 (invalid input).

### `bigOmega`

**PHP:** `bigOmega(int|string $n): int`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The number of prime factors with repeats.

**It fails when:** `n` is 0 (invalid input).

### `binomialTransform`

**PHP:** `binomialTransform(array<int, int|string> $a, ?int $outLen = null): array`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Inputs:** `a`: the input terms, at most 128 whole numbers (`i128`). `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the transformed terms.

**It fails when:** `a` has more than 128 terms, `out` is shorter than `a`, or a value does not fit `i128`.

### `inverseBinomialTransform`

**PHP:** `inverseBinomialTransform(array<int, int|string> $a, ?int $outLen = null): array`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Inputs:** `a`: the input terms, at most 128 whole numbers (`i128`). `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the original terms.

**It fails when:** `a` has more than 128 terms, `out` is shorter than `a`, or a value does not fit `i128`.

### `mobiusTransform`

**PHP:** `mobiusTransform(array<int, int|string> $a, ?int $outLen = null): array`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Inputs:** `a`: the input terms, indexed from 1 (`a[0]` is the first term). `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the transformed terms.

**It fails when:** `out` is shorter than `a` (invalid input), or a value does not fit `i128`.

### `inverseMobiusTransform`

**PHP:** `inverseMobiusTransform(array<int, int|string> $a, ?int $outLen = null): array`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Inputs:** `a`: the input terms, indexed from 1. `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the summed terms.

**It fails when:** `out` is shorter than `a` (invalid input), or a value does not fit `i128`.

### `eulerTransform`

**PHP:** `eulerTransform(array<int, int|string> $a, ?int $outLen = null, ?int $workLen = null): array`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Inputs:** `a`: the input terms, indexed from 1 (`a[0]` is the first term). `out`: a buffer at least as long as `a`. `work`: a scratch buffer at least as long as `a`.

**Result:** `out[0]` holds the first output term (index 1).

**It fails when:** `out` or `work` is shorter than `a` (invalid input), or a value does not fit `i128`.

### `inverseEulerTransform`

**PHP:** `inverseEulerTransform(array<int, int|string> $a, ?int $outLen = null, ?int $workLen = null): array`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Inputs:** `b`: the input terms, indexed from 1. `out`: a buffer at least as long as `b`. `work`: a scratch buffer at least as long as `b`.

**Result:** `out[0]` holds the first recovered term (index 1).

**It fails when:** `out` or `work` is shorter than `b` (invalid input), or a value does not fit `i128`.

### `berlekampMassey`

**PHP:** `berlekampMassey(array<int, int|string> $seq, int|string $p, ?int $outLen = null, ?int $workLen = null): array`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Inputs:** `seq`: the terms, each from 0 up to below `p`. `p`: a prime from 2 to `u64::MAX`. `out`: a buffer with at least as many places as `seq`. `work`: a scratch buffer of at least 2 times the length of `seq`, plus 2.

**Result:** The length L of the rule. The first L places of `out` hold its coefficients.

**It fails when:** `p` is not prime, a term is `p` or more, or a buffer is too short (invalid input).

### `guessLinearRecurrence`

**PHP:** `guessLinearRecurrence(array<int, int|string> $seq, ?int $outLen = null, ?int $workLen = null): ?array`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Inputs:** `seq`: the terms (`i128`). `out`: a buffer with at least as many places as `seq`. `work`: a scratch buffer of at least 5 times the length of `seq`, plus 2.

**Result:** `Some(L)` when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of `out` hold the coefficients. It gives `None` when no such rule exists.

**It fails when:** `out` or `work` is too short (invalid input), or a step of the check does not fit `i128`.

### `linearRecurrenceNth`

**PHP:** `linearRecurrenceNth(array<int, int|string> $coeffs, array<int, int|string> $init, int|string $n, ?int $workLen = null): string`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Inputs:** `coeffs`: the coefficients, at least 1, with the one for the previous term first. `init`: the first terms, as many as `coeffs`. `n`: the index, from 0. `work`: a scratch buffer at least as long as `coeffs`. It takes n steps, so a very large n is slow.

**Result:** The exact term a(n) as an `i128`.

**It fails when:** `coeffs` is empty, `init` has another length, `work` is too short, or a step does not fit `i128`.

### `linearRecurrenceNthMod`

**PHP:** `linearRecurrenceNthMod(array<int, int|string> $coeffs, array<int, int|string> $init, int|string $n, int|string $p, ?int $workLen = null): int|string`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Inputs:** `coeffs`: the coefficients, each below `p`. `init`: the first terms, each below `p`, as many as `coeffs`. `n`: the index, from 0. `p`: the modulus, 2 or more. `work`: a scratch buffer of at least 4 times the length of `coeffs`.

**Result:** The term a(n) modulo `p`.

**It fails when:** `p` is less than 2, `coeffs` is empty or has a value of `p` or more, `init` has another length or a value of `p` or more, or `work` is too short.

## Release notes

No release yet. The package is built from the source, as the Install section says.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
