# sequences for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sequences/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sequences/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sequences/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sequences/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-sequences/blob/main/blood/README.md)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds. If an answer is too big for its number type, you get an error and not a wrong number.

The Swift package `RiceMathSequences` calls the C library `ricemath_sequences_capi` of this project. It has no other dependency. It is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

The package is not on a package index. Build the C library with cargo, then use a path dependency on the `swift/` folder.

```sh
git clone https://github.com/ricemath/ricemath-sequences
cd ricemath-sequences
cargo build --release -p ricemath-sequences-capi
```

In the `Package.swift` of your program, add the package and the product:

```swift
dependencies: [.package(path: "../ricemath-sequences/swift")],
targets: [.executableTarget(name: "MyProgram", dependencies: [
    .product(name: "RiceMathSequences", package: "swift")])]
```

Build your program with the folder of the C library. Use the same folder at run time:

```sh
swift build -Xlinker -L../ricemath-sequences/target/release \
  -Xlinker -rpath -Xlinker $PWD/../ricemath-sequences/target/release
```

## Example

```swift
import RiceMathSequences

do {
    print("Ways to pick 5 of 12: \(try binomial(12, 5))")
    print("The 50th Fibonacci number: \(try fibonacci(50))")
    print("Is 1000003 prime? \(try isPrime(1_000_003))")
    print("First primes: \(try primesInto(count: 8))")
    print("Binomial transform: \(try binomialTransform([1, 1, 1, 1]))")
    print("Quality of the triple 1, 8, 9: \(try abcQuality(1, 8, 9))")
    _ = try factorial(40)
} catch let error as SequencesError {
    print("Error kind: \(error.kind)")
    print("Argument: \(error.field.isEmpty ? "none" : error.field)")
    print("Message: \(error)")
}
```

Output:

```text
Ways to pick 5 of 12: 792
The 50th Fibonacci number: 12586269025
Is 1000003 prime? true
First primes: [2, 3, 5, 7, 11, 13, 17, 19]
Binomial transform: [1, 2, 4, 8]
Quality of the triple 1, 8, 9: 1.2262943855309167
Error kind: overflow
Argument: none
Message: overflow: the term does not fit the output type
```

## Numbers

`UInt64` and `UInt32` hold the unsigned numbers. `Int128` and `UInt128` hold the 128-bit numbers of the transforms, the recurrences and the `Wide` functions. Each function is a global function that throws. A list is an `Array`. A result with two parts is a struct that is `Sendable`: `Fraction` (numerator and denominator) and `PrimeFactor` (prime and exponent). You can call every function from many threads at once. The library keeps no state.

Some functions take buffer sizes (`outLen`, `workLen`). When you give none, the package picks the sizes that the function needs.

## How to read an error

Every function that can fail throws a `SequencesError`. Its `kind` is an `ErrorKind`: `.invalidInput`, `.overflow`, `.noValue`, `.nullPointer`, `.panic` or `.unknownError`. Its `field` names the argument at fault, its `position` is the place of that argument (the first is 1), and its `reason` says why.

```swift
do {
    _ = try totient(0)
} catch let error as SequencesError {
    // error.kind is .invalidInput, error.field is "n", error.position is 1
    print(error)
}
```

## Results with a standard deviation

No call of this library gives a result with a standard deviation or a note. Each result is exact, or the call throws. The only real number is `abcQuality`. It has a `Double` form and a `Float` form, and it has no unit. The `Float` form rounds the `Double` result one time.

## Functions

Not in this language: `fibonacci_index`. It takes a 128-bit number as an argument, and Swift cannot call a C function with such an argument. The functions `is_prime_u128` and `factor_u128` of the C library are not in this package for the same reason.

`libraryVersion()` returns the version text of the core library.

### `totient`

**Swift:** `totient(_ n: UInt64) throws -> UInt64`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

### `mobius`

**Swift:** `mobius(_ n: UInt64) throws -> Int8`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

### `divisor_count`

**Swift:** `divisorCount(_ n: UInt64) throws -> UInt64`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

### `divisor_sigma`

**Swift:** `divisorSigma(_ k: UInt32, _ n: UInt64) throws -> UInt64`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

### `omega`

**Swift:** `omega(_ n: UInt64) throws -> UInt32`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

### `big_omega`

**Swift:** `bigOmega(_ n: UInt64) throws -> UInt32`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

### `binomial`

**Swift:** `binomial(_ n: UInt64, _ k: UInt64) throws -> UInt64`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

### `catalan`

**Swift:** `catalan(_ n: UInt32) throws -> UInt64`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

### `bell`

**Swift:** `bell(_ n: UInt32) throws -> UInt64`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

### `stirling2`

**Swift:** `stirling2(_ n: UInt32, _ k: UInt32) throws -> UInt64`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

### `stirling1`

**Swift:** `stirling1(_ n: UInt32, _ k: UInt32) throws -> UInt64`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

### `factorial`

**Swift:** `factorial(_ n: UInt32) throws -> UInt64`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

### `double_factorial`

**Swift:** `doubleFactorial(_ n: UInt32) throws -> UInt64`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

### `subfactorial`

**Swift:** `subfactorial(_ n: UInt32) throws -> UInt64`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

### `polygonal`

**Swift:** `polygonal(_ s: UInt32, _ n: UInt64) throws -> UInt64`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

### `pyramidal`

**Swift:** `pyramidal(_ s: UInt32, _ n: UInt64) throws -> UInt64`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

### `polygonal_index`

**Swift:** `polygonalIndex(_ s: UInt32, _ x: UInt64) throws -> UInt64?`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

### `fibonacci`

**Swift:** `fibonacci(_ n: UInt32) throws -> UInt64`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

### `lucas`

**Swift:** `lucas(_ n: UInt32) throws -> UInt64`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

### `fibonacci_into`

**Swift:** `fibonacciInto(count: Int) throws -> [UInt64]`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

### `partitions_into`

**Swift:** `partitionsInto(count: Int) throws -> [UInt64]`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

### `distinct_partitions_into`

**Swift:** `distinctPartitionsInto(count: Int) throws -> [UInt64]`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

### `primes_into`

**Swift:** `primesInto(count: Int) throws -> [UInt64]`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

### `is_prime`

**Swift:** `isPrime(_ n: UInt64) throws -> Bool`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

### `next_prime`

**Swift:** `nextPrime(_ n: UInt64) throws -> UInt64`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

### `prev_prime`

**Swift:** `prevPrime(_ n: UInt64) throws -> UInt64`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

### `nth_prime`

**Swift:** `nthPrime(_ n: UInt32) throws -> UInt64`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

### `binomial_transform`

**Swift:** `binomialTransform(_ a: [Int128], outLen: Int? = nil) throws -> [Int128]`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

### `inverse_binomial_transform`

**Swift:** `inverseBinomialTransform(_ a: [Int128], outLen: Int? = nil) throws -> [Int128]`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

### `mobius_transform`

**Swift:** `mobiusTransform(_ a: [Int128], outLen: Int? = nil) throws -> [Int128]`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

### `inverse_mobius_transform`

**Swift:** `inverseMobiusTransform(_ a: [Int128], outLen: Int? = nil) throws -> [Int128]`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

### `euler_transform`

**Swift:** `eulerTransform(_ a: [Int128], outLen: Int? = nil, workLen: Int? = nil) throws -> [Int128]`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

### `inverse_euler_transform`

**Swift:** `inverseEulerTransform(_ a: [Int128], outLen: Int? = nil, workLen: Int? = nil) throws -> [Int128]`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

### `berlekamp_massey`

**Swift:** `berlekampMassey(_ seq: [UInt64], p: UInt64, outLen: Int? = nil, workLen: Int? = nil) throws -> [UInt64]`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

### `guess_linear_recurrence`

**Swift:** `guessLinearRecurrence(_ seq: [Int128], outLen: Int? = nil, workLen: Int? = nil) throws -> [Int128]?`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

### `linear_recurrence_nth`

**Swift:** `linearRecurrenceNth(coeffs: [Int128], initial: [Int128], n: UInt64, workLen: Int? = nil) throws -> Int128`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

### `linear_recurrence_nth_mod`

**Swift:** `linearRecurrenceNthMod(coeffs: [UInt64], initial: [UInt64], n: UInt64, p: UInt64, workLen: Int? = nil) throws -> UInt64`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

## Table of the functions

Each line gives one function with its inputs and its result. The `Wide` calls use 128-bit numbers.

| Swift call | Inputs | Result |
|---|---|---|
| `totient(_ n: UInt64)` | `n` (1 or more, a count) | count of whole numbers |
| `mobius(_ n: UInt64)` | `n` (1 or more) | -1, 0 or 1 |
| `divisorCount(_ n: UInt64)` | `n` (1 or more) | count of divisors |
| `divisorSigma(_ k: UInt32, _ n: UInt64)` | `k` (power), `n` (1 or more) | sum of divisor powers |
| `omega(_ n: UInt64)` | `n` (1 or more) | count of distinct primes |
| `bigOmega(_ n: UInt64)` | `n` (1 or more) | count of primes with multiplicity |
| `binomial(_ n: UInt64, _ k: UInt64)` | `n`, `k` (counts) | count of subsets |
| `catalan(_ n: UInt32)` | `n` (index) | count |
| `bell(_ n: UInt32)` | `n` (index) | count of set partitions |
| `stirling2(_ n: UInt32, _ k: UInt32)` | `n`, `k` (counts) | count |
| `stirling1(_ n: UInt32, _ k: UInt32)` | `n`, `k` (counts) | count |
| `factorial(_ n: UInt32)` | `n` (index) | whole number |
| `doubleFactorial(_ n: UInt32)` | `n` (index) | whole number |
| `subfactorial(_ n: UInt32)` | `n` (index) | count of derangements |
| `polygonal(_ s: UInt32, _ n: UInt64)` | `s` (number of sides), `n` (index) | whole number |
| `pyramidal(_ s: UInt32, _ n: UInt64)` | `s` (number of sides), `n` (index) | whole number |
| `polygonalIndex(_ s: UInt32, _ x: UInt64)` | `s` (number of sides), `x` (whole number) | index, or `nil` |
| `fibonacci(_ n: UInt32)` | `n` (index) | whole number |
| `lucas(_ n: UInt32)` | `n` (index) | whole number |
| `fibonacciInto(count: Int)` | `count` (number of terms) | list of whole numbers |
| `partitionsInto(count: Int)` | `count` (number of terms) | list of counts |
| `distinctPartitionsInto(count: Int)` | `count` (number of terms) | list of counts |
| `primesInto(count: Int)` | `count` (number of primes) | list of primes |
| `isPrime(_ n: UInt64)` | `n` | `true` or `false` |
| `nextPrime(_ n: UInt64)` | `n` | prime |
| `prevPrime(_ n: UInt64)` | `n` | prime |
| `nthPrime(_ n: UInt32)` | `n` (one-based index) | prime |
| `binomialTransform(_ a: [Int128], outLen: Int? = nil)` | `a` (terms), `outLen` (size of the buffer) | list of terms |
| `inverseBinomialTransform(_ a: [Int128], outLen: Int? = nil)` | `a` (terms), `outLen` | list of terms |
| `mobiusTransform(_ a: [Int128], outLen: Int? = nil)` | `a` (terms), `outLen` | list of terms |
| `inverseMobiusTransform(_ a: [Int128], outLen: Int? = nil)` | `a` (terms), `outLen` | list of terms |
| `eulerTransform(_ a: [Int128], outLen: Int? = nil, workLen: Int? = nil)` | `a` (terms), `outLen`, `workLen` (sizes of the buffers) | list of terms |
| `inverseEulerTransform(_ a: [Int128], outLen: Int? = nil, workLen: Int? = nil)` | `a` (terms), `outLen`, `workLen` | list of terms |
| `berlekampMassey(_ seq: [UInt64], p: UInt64, outLen: Int? = nil, workLen: Int? = nil)` | `seq` (terms), `p` (prime modulus), buffer sizes | list of coefficients |
| `guessLinearRecurrence(_ seq: [Int128], outLen: Int? = nil, workLen: Int? = nil)` | `seq` (terms), buffer sizes | list of coefficients, or `nil` |
| `linearRecurrenceNth(coeffs: [Int128], initial: [Int128], n: UInt64, workLen: Int? = nil)` | `coeffs`, `initial` (terms), `n` (index), `workLen` | whole number |
| `linearRecurrenceNthMod(coeffs: [UInt64], initial: [UInt64], n: UInt64, p: UInt64, workLen: Int? = nil)` | `coeffs`, `initial` (terms), `n` (index), `p` (modulus), `workLen` | whole number below `p` |
| `factor(_ n: UInt64)` | `n` (1 or more) | list of primes with exponents |
| `radical(_ n: UInt64)` | `n` (1 or more) | whole number |
| `primeCount(_ x: UInt64)` | `x` | count of primes |
| `motzkin(_ n: UInt32)` | `n` (index) | whole number |
| `motzkinWide(_ n: UInt32)` | `n` (index) | whole number |
| `schroederLarge(_ n: UInt32)` | `n` (index) | whole number |
| `schroederLargeWide(_ n: UInt32)` | `n` (index) | whole number |
| `schroederSmall(_ n: UInt32)` | `n` (index) | whole number |
| `schroederSmallWide(_ n: UInt32)` | `n` (index) | whole number |
| `zigzag(_ n: UInt32)` | `n` (index) | whole number |
| `zigzagWide(_ n: UInt32)` | `n` (index) | whole number |
| `bernoulli(_ n: UInt32)` | `n` (index) | `Fraction` (numerator, denominator) |
| `genocchi(_ n: UInt32)` | `n` (index) | whole number |
| `abcQuality(_ a: UInt64, _ b: UInt64, _ c: UInt64)` | `a`, `b`, `c` (whole numbers) | `Double`, no unit |
| `abcQuality(_ a: UInt64, _ b: UInt64, _ c: UInt64, as: Float.Type)` | `a`, `b`, `c` (whole numbers) | `Float`, no unit |
| `libraryVersion()` | none | text |

## Release notes

This is the first release of the Swift package. It has the functions of the table above, for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
