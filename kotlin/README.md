# sequences for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sequences/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sequences/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sequences/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sequences/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-sequences/blob/main/blood/README.md)


This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds. If an answer is too big for its number type, you get an error and not a wrong number.

The Kotlin package `com.ricemath.sequences.kotlin` is a thin layer over the Java package of this project. It does no calculation of its own. It adds named and default arguments, and it gives each result its field names. It runs on the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

You need Java 22 or later, `javac`, `kotlinc` and the C library of this project. Build from the source folder of this repository with `javac` and `kotlinc`:

```bash
cargo build --release -p ricemath-sequences-capi
mkdir -p build/java build/kotlin
javac --release 22 -d build/java $(find java/src/main -name '*.java')
kotlinc -jvm-target 22 -cp build/java -d build/kotlin $(find kotlin/src/main -name '*.kt')
```

Put `build/java` and `build/kotlin` on the class path of your program, with `kotlin-stdlib.jar` from the `lib` folder of your Kotlin install. Run your program with `--enable-native-access=ALL-UNNAMED`. Tell the package where the C library is with the system property `ricemath.sequences.lib`, the path of the file. For example: `-Dricemath.sequences.lib=$PWD/target/release/libricemath_sequences_capi.so`. The environment variable `RICEMATH_SEQUENCES_LIB` does the same. The file is `libricemath_sequences_capi.so` on Linux, `libricemath_sequences_capi.dylib` on macOS and `ricemath_sequences_capi.dll` on Windows.

## Example

```kotlin
import com.ricemath.sequences.kotlin.Sequences
import com.ricemath.sequences.kotlin.SequencesException
import java.math.BigInteger

fun main() {
    println("Ways to pick 5 of 12: ${Sequences.binomial(n = 12, k = 5)}")
    println("The 50th Fibonacci number: ${Sequences.fibonacci(50)}")
    println("Is 1000003 prime? ${Sequences.isPrime(1_000_003L)}")
    val primes = LongArray(8)
    Sequences.primesInto(primes)
    println("First primes: ${primes.joinToString(", ", "[", "]")}")
    val ones = Array(4) { BigInteger.ONE }
    println("Binomial transform: ${Sequences.binomialTransform(ones).joinToString(", ", "[", "]")}")
    try {
        Sequences.factorial(40)
    } catch (e: SequencesException) {
        println("Error kind: ${e.kind()}")
        println("Message: ${e.message}")
    }
}
```

Output:

```text
Ways to pick 5 of 12: 792
The 50th Fibonacci number: 12586269025
Is 1000003 prime? true
First primes: [2, 3, 5, 7, 11, 13, 17, 19]
Binomial transform: [1, 2, 4, 8]
Error kind: OVERFLOW
Message: OVERFLOW: the term does not fit the output type
```

## Numbers

A `Long` stands for an unsigned 64-bit number, and an `Int` stands for an unsigned 32-bit number, where this page says unsigned. Print an unsigned `Long` with `java.lang.Long.toUnsignedString`. A 128-bit number is a `BigInteger`. A value that does not fit the 128-bit type is rejected as invalid input. A list of 64-bit numbers is a `LongArray` and a list of 128-bit numbers is an `Array<BigInteger>`. A function that can have no answer gives `null`. The C library has no 32-bit float form and no uncertain form, so every function has one form only. No function gives a standard deviation or a note with it. The library has no `bulk` or `batch` call. You can call all functions from many threads.

## How to read an error

Every error is a `SequencesException`. It is an unchecked exception. `kind()` gives an `ErrorKind`: `INVALID_INPUT`, `OVERFLOW`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` or `LIBRARY_UNAVAILABLE`. `position()` is the place of the bad argument, counted from 1, or 0. `field()` and `reason()` are text. `expected()`, `found()` and `index()` give a count when the library has one, and `expectedValue()` and `foundValue()` give a number when it has one. No error stops the program.

```kotlin
try {
    Sequences.totient(0)
} catch (e: SequencesException) {
    // e.kind() is INVALID_INPUT, e.field() is "n", e.position() is 1
}
```

Some functions take buffer sizes `outLen` and `workLen`. Leave them out and the function picks the sizes that it needs. Give both or none: one size alone is an `IllegalArgumentException`.

## Functions

Not in this language: `error_kind`, `error_kind_name`, `is_prime_u128`, `factor`, `factor_u128`, `radical`, `abc_quality`. The first two turn a status code into a kind or a name. The package does this inside `SequencesException` and `ErrorKind`, so a status code never reaches your program. The Java package has no method for the others. The file `kotlin/not-in-this-package.tsv` gives the reason for each missing function. The C library has the prime count (`prime_count` and `prime_count_work_len`). This package does not wrap it, because the work buffer of `prime_count` can reach 2^33 entries. Use the C library for it.

`version` returns the version text of the core library. Call `Sequences.version()`.

| Function | Inputs, with their units | Result, with its unit |
|---|---|---|
| `fibonacci` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `lucas` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `fibonacciInto` | `out`: list of unsigned 64-bit numbers | nothing; fills the list you give |
| `fibonacciIndex` | `x`: 128-bit number | index (count), or null |
| `binomial` | `n`: unsigned 64-bit number; `k`: unsigned 64-bit number | unsigned 64-bit number |
| `catalan` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `bell` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `stirling2` | `n`: unsigned 32-bit number; `k`: unsigned 32-bit number | unsigned 64-bit number |
| `stirling1` | `n`: unsigned 32-bit number; `k`: unsigned 32-bit number | unsigned 64-bit number |
| `factorial` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `doubleFactorial` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `subfactorial` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `polygonal` | `sides`: unsigned 32-bit number; `n`: unsigned 64-bit number | unsigned 64-bit number |
| `pyramidal` | `sides`: unsigned 32-bit number; `n`: unsigned 64-bit number | unsigned 64-bit number |
| `polygonalIndex` | `sides`: unsigned 32-bit number; `x`: unsigned 64-bit number | unsigned 64-bit index, or null |
| `partitionsInto` | `out`: list of unsigned 64-bit numbers | nothing; fills the list you give |
| `distinctPartitionsInto` | `out`: list of unsigned 64-bit numbers | nothing; fills the list you give |
| `isPrime` | `n`: unsigned 64-bit number | true or false |
| `nextPrime` | `n`: unsigned 64-bit number | unsigned 64-bit number |
| `prevPrime` | `n`: unsigned 64-bit number | unsigned 64-bit number |
| `primesInto` | `out`: list of unsigned 64-bit numbers | nothing; fills the list you give |
| `nthPrime` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `totient` | `n`: unsigned 64-bit number | unsigned 64-bit number |
| `mobius` | `n`: unsigned 64-bit number | signed count: -1, 0 or 1 |
| `divisorCount` | `n`: unsigned 64-bit number | unsigned 64-bit number |
| `divisorSigma` | `k`: unsigned 32-bit number; `n`: unsigned 64-bit number | unsigned 64-bit number |
| `omega` | `n`: unsigned 64-bit number | unsigned 32-bit count |
| `bigOmega` | `n`: unsigned 64-bit number | unsigned 32-bit count |
| `binomialTransform` | `a`: list of 128-bit numbers; `outLen`: count, default: the size the function needs | list of 128-bit numbers |
| `inverseBinomialTransform` | `a`: list of 128-bit numbers; `outLen`: count, default: the size the function needs | list of 128-bit numbers |
| `mobiusTransform` | `a`: list of 128-bit numbers; `outLen`: count, default: the size the function needs | list of 128-bit numbers |
| `inverseMobiusTransform` | `a`: list of 128-bit numbers; `outLen`: count, default: the size the function needs | list of 128-bit numbers |
| `eulerTransform` | `a`: list of 128-bit numbers; `outLen`: count, default: the size the function needs; `workLen`: count, default: the size the function needs | list of 128-bit numbers |
| `inverseEulerTransform` | `a`: list of 128-bit numbers; `outLen`: count, default: the size the function needs; `workLen`: count, default: the size the function needs | list of 128-bit numbers |
| `berlekampMassey` | `seq`: list of unsigned 64-bit numbers; `p`: unsigned 64-bit number; `outLen`: count, default: the size the function needs; `workLen`: count, default: the size the function needs | list of unsigned 64-bit numbers |
| `guessLinearRecurrence` | `seq`: list of 128-bit numbers; `outLen`: count, default: the size the function needs; `workLen`: count, default: the size the function needs | list of 128-bit numbers, or null |
| `linearRecurrenceNth` | `coeffs`: list of 128-bit numbers; `init`: list of 128-bit numbers; `n`: unsigned 64-bit number; `workLen`: count, default: the size the function needs | 128-bit number |
| `linearRecurrenceNthMod` | `coeffs`: list of unsigned 64-bit numbers; `init`: list of unsigned 64-bit numbers; `n`: unsigned 64-bit number; `p`: unsigned 64-bit number; `workLen`: count, default: the size the function needs | unsigned 64-bit number |
| `motzkin` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `motzkinU128` | `n`: unsigned 32-bit number | 128-bit number |
| `schroederLarge` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `schroederLargeU128` | `n`: unsigned 32-bit number | 128-bit number |
| `schroederSmall` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `schroederSmallU128` | `n`: unsigned 32-bit number | 128-bit number |
| `zigzag` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `zigzagU128` | `n`: unsigned 32-bit number | 128-bit number |
| `zigzagWorkLen` | `n`: unsigned 32-bit number | unsigned 64-bit number |
| `bernoulli` | `n`: unsigned 32-bit number | exact fraction (numerator, denominator) |
| `genocchi` | `n`: unsigned 32-bit number | 128-bit number |
| `version` | none | text |

### `fibonacci`

**Kotlin:** `fun fibonacci(n: Int): Long`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Inputs:** `n`: the index, a whole number from 0 up. Counting starts at 0, so F(0) is 0 and F(1) is 1. The output type is `u64` (up to n = 93) or `u128` (up to n = 186).

**Result:** The Fibonacci number F(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `lucas`

**Kotlin:** `fun lucas(n: Int): Long`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Inputs:** `n`: the index, a whole number from 0 up. L(0) is 2 and L(1) is 1. The output type is `u64` or `u128`.

**Result:** The Lucas number L(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `fibonacciInto`

**Kotlin:** `fun fibonacciInto(out: LongArray)`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Inputs:** `out`: a buffer that you give. Its length is the number of terms. It can hold at most 94 terms for `u64` or 187 for `u128`.

**Result:** `out[i]` holds F(i) for each place i.

**It fails when:** A term does not fit the output type.

### `fibonacciIndex`

**Kotlin:** `fun fibonacciIndex(x: BigInteger): Int?`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Inputs:** `x`: any `u128` value, 0 or more.

**Result:** `Some(n)` when x is the Fibonacci number F(n), and `None` otherwise.

**It fails when:** It never fails.

### `binomial`

**Kotlin:** `fun binomial(n: Long, k: Long): Long`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Inputs:** `n`: the number of things, 0 to `u64::MAX`. `k`: the number to pick, 0 to `u64::MAX`. When k is more than n, the answer is 0.

**Result:** The binomial coefficient C(n, k).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `catalan`

**Kotlin:** `fun catalan(n: Int): Long`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Inputs:** `n`: a whole number from 0 up. Values above 1000 always overflow.

**Result:** The Catalan number C(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `bell`

**Kotlin:** `fun bell(n: Int): Long`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Inputs:** `n`: the size of the set, a whole number. Values of 64 or more always overflow.

**Result:** The Bell number B(n).

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `stirling2`

**Kotlin:** `fun stirling2(n: Int, k: Int): Long`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Inputs:** `n`: the number of things, 0 to 65535. `k`: the number of groups, a whole number. When k is more than n, the answer is 0.

**Result:** The Stirling number of the second kind S(n, k).

**It fails when:** `n` is more than 65535 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

### `stirling1`

**Kotlin:** `fun stirling1(n: Int, k: Int): Long`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Inputs:** `n`: the number of things, 0 to 65535. `k`: the number of cycles, a whole number. When k is more than n, the answer is 0.

**Result:** The unsigned Stirling number of the first kind c(n, k).

**It fails when:** `n` is more than 65535 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

### `factorial`

**Kotlin:** `fun factorial(n: Int): Long`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Inputs:** `n`: a whole number from 0 up. 0! is 1. The last fit is 20! for `u64` and 34! for `u128`.

**Result:** n!

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `doubleFactorial`

**Kotlin:** `fun doubleFactorial(n: Int): Long`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Inputs:** `n`: a whole number from 0 up. 0!! is 1.

**Result:** n!!

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `subfactorial`

**Kotlin:** `fun subfactorial(n: Int): Long`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Inputs:** `n`: a whole number from 0 to `u32::MAX`.

**Result:** The subfactorial !n.

**It fails when:** The exact answer does not fit the output type (`u64` or `u128`).

### `polygonal`

**Kotlin:** `fun polygonal(sides: Int, n: Long): Long`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Inputs:** `s`: the number of sides, 3 to `u32::MAX`. `n`: the index, 0 to `u64::MAX`.

**Result:** The n-th s-gonal number.

**It fails when:** `s` is less than 3 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

### `pyramidal`

**Kotlin:** `fun pyramidal(sides: Int, n: Long): Long`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Inputs:** `s`: the number of sides, 3 to `u32::MAX`. `n`: the number of layers, 0 to `u64::MAX`. Zero layers give 0.

**Result:** The s-gonal pyramidal number.

**It fails when:** `s` is less than 3 (invalid input), or the exact answer does not fit the output type (`u64` or `u128`).

### `polygonalIndex`

**Kotlin:** `fun polygonalIndex(sides: Int, x: Long): Long?`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Inputs:** `s`: the number of sides, 3 to `u32::MAX`. `x`: the number to test, 0 to `u64::MAX`.

**Result:** `Some(n)` when x is the n-th s-gonal number, and `None` otherwise.

**It fails when:** `s` is less than 3 (invalid input).

### `partitionsInto`

**Kotlin:** `fun partitionsInto(out: LongArray)`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Inputs:** `out`: a buffer that you give. Its length is the number of terms, so the largest n is length minus 1. At most 417 terms fit `u64`, and at most 1459 fit `u128`.

**Result:** `out[n]` holds p(n), the number of partitions of n.

**It fails when:** A term does not fit the output type.

### `distinctPartitionsInto`

**Kotlin:** `fun distinctPartitionsInto(out: LongArray)`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Inputs:** `out`: a buffer that you give. Its length is the number of terms. At most 792 terms fit `u64`, and at most 2822 fit `u128`.

**Result:** `out[n]` holds q(n), the number of partitions of n into different parts.

**It fails when:** A term does not fit the output type.

### `isPrime`

**Kotlin:** `fun isPrime(n: Long): Boolean`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Inputs:** `n`: any `u64` value. Numbers below 2 are not prime.

**Result:** `true` or `false`. The answer is exact for every `u64`.

**It fails when:** It never fails.

### `nextPrime`

**Kotlin:** `fun nextPrime(n: Long): Long`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Inputs:** `n`: any `u64` value. The answer is above n, also when n is prime.

**Result:** The smallest prime above n.

**It fails when:** No larger prime fits `u64`. The largest `u64` prime is 18446744073709551557.

### `prevPrime`

**Kotlin:** `fun prevPrime(n: Long): Long`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Inputs:** `n`: a `u64` value of at least 3.

**Result:** The largest prime below n.

**It fails when:** `n` is 2 or less, because no prime exists below 2 (no value).

### `primesInto`

**Kotlin:** `fun primesInto(out: LongArray)`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Inputs:** `out`: a buffer that you give. Its length is the number of primes, not a limit on their size.

**Result:** `out[i]` holds the (i+1)-th prime, so `out[0]` is 2.

**It fails when:** It never fails.

### `nthPrime`

**Kotlin:** `fun nthPrime(n: Int): Long`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Inputs:** `n`: the place, 1 to `u32::MAX`.

**Result:** The n-th prime.

**It fails when:** `n` is 0 (invalid input), or the prime does not fit `u64`.

### `totient`

**Kotlin:** `fun totient(n: Long): Long`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Inputs:** `n`: 1 to `u64::MAX`. totient(1) is 1.

**Result:** Euler's totient of n.

**It fails when:** `n` is 0 (invalid input).

### `mobius`

**Kotlin:** `fun mobius(n: Long): Int`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The Moebius value: -1, 0 or 1.

**It fails when:** `n` is 0 (invalid input).

### `divisorCount`

**Kotlin:** `fun divisorCount(n: Long): Long`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The number of divisors of n.

**It fails when:** `n` is 0 (invalid input).

### `divisorSigma`

**Kotlin:** `fun divisorSigma(k: Int, n: Long): Long`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Inputs:** `k`: the power, 0 to `u32::MAX`. `n`: 1 to `u64::MAX`.

**Result:** The sum of d to the power k, over all divisors d of n.

**It fails when:** `n` is 0 (invalid input). Or the exact answer does not fit the output type (`u64` or `u128`).

### `omega`

**Kotlin:** `fun omega(n: Long): Int`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The number of different prime factors.

**It fails when:** `n` is 0 (invalid input).

### `bigOmega`

**Kotlin:** `fun bigOmega(n: Long): Int`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Inputs:** `n`: 1 to `u64::MAX`.

**Result:** The number of prime factors with repeats.

**It fails when:** `n` is 0 (invalid input).

### `binomialTransform`

**Kotlin:** `fun binomialTransform(a: Array<BigInteger>, outLen: Int? = null): Array<BigInteger>`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Inputs:** `a`: the input terms, at most 128 whole numbers (`i128`). `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the transformed terms.

**It fails when:** `a` has more than 128 terms, `out` is shorter than `a`, or a value does not fit `i128`.

### `inverseBinomialTransform`

**Kotlin:** `fun inverseBinomialTransform(a: Array<BigInteger>, outLen: Int? = null): Array<BigInteger>`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Inputs:** `a`: the input terms, at most 128 whole numbers (`i128`). `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the original terms.

**It fails when:** `a` has more than 128 terms, `out` is shorter than `a`, or a value does not fit `i128`.

### `mobiusTransform`

**Kotlin:** `fun mobiusTransform(a: Array<BigInteger>, outLen: Int? = null): Array<BigInteger>`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Inputs:** `a`: the input terms, indexed from 1 (`a[0]` is the first term). `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the transformed terms.

**It fails when:** `out` is shorter than `a` (invalid input), or a value does not fit `i128`.

### `inverseMobiusTransform`

**Kotlin:** `fun inverseMobiusTransform(a: Array<BigInteger>, outLen: Int? = null): Array<BigInteger>`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Inputs:** `a`: the input terms, indexed from 1. `out`: a buffer that is at least as long as `a`.

**Result:** `out` holds the summed terms.

**It fails when:** `out` is shorter than `a` (invalid input), or a value does not fit `i128`.

### `eulerTransform`

**Kotlin:** `fun eulerTransform(a: Array<BigInteger>, outLen: Int? = null, workLen: Int? = null): Array<BigInteger>`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Inputs:** `a`: the input terms, indexed from 1 (`a[0]` is the first term). `out`: a buffer at least as long as `a`. `work`: a scratch buffer at least as long as `a`.

**Result:** `out[0]` holds the first output term (index 1).

**It fails when:** `out` or `work` is shorter than `a` (invalid input), or a value does not fit `i128`.

### `inverseEulerTransform`

**Kotlin:** `fun inverseEulerTransform(a: Array<BigInteger>, outLen: Int? = null, workLen: Int? = null): Array<BigInteger>`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Inputs:** `b`: the input terms, indexed from 1. `out`: a buffer at least as long as `b`. `work`: a scratch buffer at least as long as `b`.

**Result:** `out[0]` holds the first recovered term (index 1).

**It fails when:** `out` or `work` is shorter than `b` (invalid input), or a value does not fit `i128`.

### `berlekampMassey`

**Kotlin:** `fun berlekampMassey(seq: LongArray, p: Long, outLen: Int? = null, workLen: Int? = null): LongArray`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Inputs:** `seq`: the terms, each from 0 up to below `p`. `p`: a prime from 2 to `u64::MAX`. `out`: a buffer with at least as many places as `seq`. `work`: a scratch buffer of at least 2 times the length of `seq`, plus 2.

**Result:** The length L of the rule. The first L places of `out` hold its coefficients.

**It fails when:** `p` is not prime, a term is `p` or more, or a buffer is too short (invalid input).

### `guessLinearRecurrence`

**Kotlin:** `fun guessLinearRecurrence(seq: Array<BigInteger>, outLen: Int? = null, workLen: Int? = null): Array<BigInteger>?`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Inputs:** `seq`: the terms (`i128`). `out`: a buffer with at least as many places as `seq`. `work`: a scratch buffer of at least 5 times the length of `seq`, plus 2.

**Result:** `Some(L)` when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of `out` hold the coefficients. It gives `None` when no such rule exists.

**It fails when:** `out` or `work` is too short (invalid input), or a step of the check does not fit `i128`.

### `linearRecurrenceNth`

**Kotlin:** `fun linearRecurrenceNth(coeffs: Array<BigInteger>, init: Array<BigInteger>, n: Long, workLen: Int? = null): BigInteger`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Inputs:** `coeffs`: the coefficients, at least 1, with the one for the previous term first. `init`: the first terms, as many as `coeffs`. `n`: the index, from 0. `work`: a scratch buffer at least as long as `coeffs`. It takes n steps, so a very large n is slow.

**Result:** The exact term a(n) as an `i128`.

**It fails when:** `coeffs` is empty, `init` has another length, `work` is too short, or a step does not fit `i128`.

### `linearRecurrenceNthMod`

**Kotlin:** `fun linearRecurrenceNthMod(coeffs: LongArray, init: LongArray, n: Long, p: Long, workLen: Int? = null): Long`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Inputs:** `coeffs`: the coefficients, each below `p`. `init`: the first terms, each below `p`, as many as `coeffs`. `n`: the index, from 0. `p`: the modulus, 2 or more. `work`: a scratch buffer of at least 4 times the length of `coeffs`.

**Result:** The term a(n) modulo `p`.

**It fails when:** `p` is less than 2, `coeffs` is empty or has a value of `p` or more, `init` has another length or a value of `p` or more, or `work` is too short.

### `motzkin`

**Kotlin:** `fun motzkin(n: Int): Long`

**In plain words:** Tells you the n-th Motzkin number. It counts the ways to draw non-crossing chords between n points on a circle. Use it to count such structures.

**Inputs:** `n`: the index, a whole number from 0.

**Result:** The Motzkin number, as an unsigned 64-bit number.

**It fails when:** The exact answer does not fit the output type. Use the `U128` form for a wider result.

### `motzkinU128`

**Kotlin:** `fun motzkinU128(n: Int): BigInteger`

**In plain words:** Tells you the n-th Motzkin number, checked in 128 bits.

**Inputs:** `n`: the index, a whole number from 0.

**Result:** The Motzkin number, as a `BigInteger`.

**It fails when:** The exact answer does not fit the output type.

### `schroederLarge`

**Kotlin:** `fun schroederLarge(n: Int): Long`

**In plain words:** Tells you the n-th large Schroeder number. It counts lattice paths with diagonal steps that stay on one side of the diagonal. Use it to count such structures.

**Inputs:** `n`: the index, a whole number from 0.

**Result:** The large Schroeder number, as an unsigned 64-bit number.

**It fails when:** The exact answer does not fit the output type. Use the `U128` form for a wider result.

### `schroederLargeU128`

**Kotlin:** `fun schroederLargeU128(n: Int): BigInteger`

**In plain words:** Tells you the n-th large Schroeder number, checked in 128 bits.

**Inputs:** `n`: the index, a whole number from 0.

**Result:** The large Schroeder number, as a `BigInteger`.

**It fails when:** The exact answer does not fit the output type.

### `schroederSmall`

**Kotlin:** `fun schroederSmall(n: Int): Long`

**In plain words:** Tells you the n-th small Schroeder number. It is half of the large one for n above 0. Use it to count such structures.

**Inputs:** `n`: the index, a whole number from 0.

**Result:** The small Schroeder number, as an unsigned 64-bit number.

**It fails when:** The exact answer does not fit the output type. Use the `U128` form for a wider result.

### `schroederSmallU128`

**Kotlin:** `fun schroederSmallU128(n: Int): BigInteger`

**In plain words:** Tells you the n-th small Schroeder number, checked in 128 bits.

**Inputs:** `n`: the index, a whole number from 0.

**Result:** The small Schroeder number, as a `BigInteger`.

**It fails when:** The exact answer does not fit the output type.

### `zigzag`

**Kotlin:** `fun zigzag(n: Int): Long`

**In plain words:** Tells you the n-th zigzag (Euler up/down) number. It counts the alternating permutations of n items. The method makes its own work buffer.

**Inputs:** `n`: the index, a whole number from 0. An index above 200 always overflows.

**Result:** The zigzag number, as an unsigned 64-bit number.

**It fails when:** The exact answer does not fit the output type. Use `zigzagU128` for a wider result.

### `zigzagU128`

**Kotlin:** `fun zigzagU128(n: Int): BigInteger`

**In plain words:** Tells you the n-th zigzag number, checked in 128 bits.

**Inputs:** `n`: the index, a whole number from 0.

**Result:** The zigzag number, as a `BigInteger`.

**It fails when:** The exact answer does not fit the output type.

### `zigzagWorkLen`

**Kotlin:** `fun zigzagWorkLen(n: Int): Long`

**In plain words:** Tells you how many 128-bit work entries the C library needs for index n. The Java methods make their own buffer, so you need this only to compare with the C library.

**Inputs:** `n`: the index, a whole number from 0.

**Result:** 2 (n + 1).

**It fails when:** It does not fail.

### `bernoulli`

**Kotlin:** `fun bernoulli(n: Int): Fraction`

**In plain words:** Tells you the n-th Bernoulli number as a fraction in lowest terms. B(1) is -1/2.

**Inputs:** `n`: the index, a whole number from 0. Values of 64 or more always overflow.

**Result:** A `Fraction` with a `numerator` and a `denominator`.

**It fails when:** The exact answer does not fit the output type.

### `genocchi`

**Kotlin:** `fun genocchi(n: Int): BigInteger`

**In plain words:** Tells you the n-th Genocchi number. It is a whole number that can be negative.

**Inputs:** `n`: the index, a whole number from 0.

**Result:** The Genocchi number, checked in 128 bits.

**It fails when:** The exact answer does not fit the output type.

Not in this language: `is_prime_u128`, `factor`, `factor_u128`, `radical`, `abc_quality`.

## Release notes

The first Kotlin package. It has one function for each function of the Java package.

More: [the Kotlin directory on GitHub](https://github.com/ricemath/ricemath-sequences/tree/main/kotlin).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
