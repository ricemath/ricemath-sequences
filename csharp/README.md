# RiceMath.Sequences for .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sequences/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sequences/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sequences/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sequences/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-sequences/blob/main/blood/README.md)

Exact integer sequences over the RiceMath C library. Every result is exact; an overflow is a `SequencesException`.

## Install

Install the package with:

```sh
dotnet add package RiceMath.Sequences
```

If the registry does not have this version, build it from the source. Use the .NET SDK and Rust:

```sh
git clone https://github.com/ricemath/ricemath-sequences
cd ricemath-sequences
cargo build --release -p ricemath-sequences-capi
dotnet build csharp/src/RiceMath.Sequences.csproj
dotnet add reference <path of the copy>/csharp/src/RiceMath.Sequences.csproj
```

Set the environment variable `RICEMATH_SEQUENCES_LIB` to the full path of the C library you built. The file is `libricemath_sequences_capi.so` on Linux, `libricemath_sequences_capi.dylib` on macOS and `ricemath_sequences_capi.dll` on Windows. It is in `target/release/`.

The package will carry the C library. Then you install no other library and set no variable.

## Platforms

The package has the C library in `runtimes/<rid>/native/` for these platforms:

| Runtime id | Platform |
| --- | --- |
| `linux-x64` | Linux, x86-64 |
| `linux-arm64` | Linux, ARM64 |
| `osx-x64` | macOS, Intel |
| `osx-arm64` | macOS, Apple silicon |
| `win-x64` | Windows, x86-64 |

Not built: `win-arm64`. The workflow `c-release.yml` builds no Windows ARM64 library, so the package has none. On that platform build the C library yourself and set the variable `RICEMATH_SEQUENCES_LIB` to the full path of the file.

## Build from source

`bash csharp/pack.sh` packs the package for this platform into `target/csharp/pkg/`, checks its metadata and replays the reference data against it from that local folder. The gate runs this script. The workflow `.github/workflows/nuget.yml` builds all platforms, runs the same script on each and keeps the package as the artifact `nuget-package`. It publishes nothing.

rm_sequences_error_kind is not wrapped. placeholder

## Functions

Each short example is a function body. Use it in a top-level program with `using RiceMath.Sequences;` (and `using System;`).

All inputs and outputs have no physical unit. Counts, indices, terms and remainders are dimensionless.

A function that cannot give an exact result throws `SequencesException`. Its `Kind` is `ErrorKind.InvalidInput`, `ErrorKind.Overflow` or `ErrorKind.NoValue`. An overflow throws; it never gives a wrong number.

`ulong` is an unsigned 64-bit number. `Int128` and `UInt128` are the 128-bit .NET types. A function that finds no match returns `null`.

#### Group: Fibonacci and Lucas numbers

### `Fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Call:** `public static ulong Fibonacci(uint n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint` | none | index | 0 to 4294967295 |

`n`: the index, a whole number from 0 up. Counting starts at 0, so F(0) is 0 and F(1) is 1. The output type is `ulong` (up to n = 93).

**Result:** `ulong`. Unit: none. The Fibonacci number F(n).

**Errors:** The exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `Lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Call:** `public static ulong Lucas(uint n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint` | none | index | 0 to 4294967295 |

`n`: the index, a whole number from 0 up. L(0) is 2 and L(1) is 1.

**Result:** `ulong`. Unit: none. The Lucas number L(n).

**Errors:** The exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `FibonacciInto`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Call:** `public static ulong[] FibonacciInto(int count)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `count` | `int` | none | number of terms | 0 to 94 |

`count`: the number of terms, a whole number. It can hold at most 94 terms for `ulong`.

**Result:** `ulong[]`. Unit: none. Place i of the result holds F(i).

**Errors:** A term does not fit the output type. It throws `SequencesException`.

**Method:** It adds the two previous terms along the result array.

### `FibonacciIndex`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Call:** `public static uint? FibonacciIndex(UInt128 x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `UInt128` | none | number to test | 0 to 2^128 - 1 |

`x`: any `UInt128` value, 0 or more.

**Result:** `uint?`. Unit: none. The value `n` when x is the Fibonacci number F(n), and `null` otherwise.

**Errors:** It never fails.

**Method:** It walks up the Fibonacci numbers until it reaches or passes x.

**Example:**

```csharp
Console.WriteLine(Sequences.Fibonacci(10));
Console.WriteLine(Sequences.Lucas(10));
Console.WriteLine(string.Join(" ", Sequences.FibonacciInto(8)));
Console.WriteLine(Sequences.FibonacciIndex(55));
```

```text
55
123
0 1 1 2 3 5 8 13
10
```

#### Group: Counting numbers

### `Binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Call:** `public static ulong Binomial(ulong n, ulong k)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `ulong` | none | set size | 0 to 2^64 - 1 |
| `k` | `ulong` | none | pick count | 0 to 2^64 - 1 |

`n`: the number of things, 0 to 2^64 - 1. `k`: the number to pick, 0 to 2^64 - 1. When k is more than n, the answer is 0.

**Result:** `ulong`. Unit: none. The binomial coefficient C(n, k).

**Errors:** The exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

### `Catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Call:** `public static ulong Catalan(uint n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint` | none | index | 0 to 4294967295 |

`n`: a whole number from 0 up. Values above 1000 always overflow.

**Result:** `ulong`. Unit: none. The Catalan number C(n).

**Errors:** The exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It builds each term from the term before it with an exact division.

### `Bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Call:** `public static ulong Bell(uint n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint` | none | set size | 0 to 4294967295 |

`n`: the size of the set, a whole number. Values of 64 or more always overflow.

**Result:** `ulong`. Unit: none. The Bell number B(n).

**Errors:** The exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It builds a triangle of sums, row by row, and reads the last entry.

### `Stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Call:** `public static ulong Stirling2(uint n, uint k)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint` | none | number of things | 0 to 65535 |
| `k` | `uint` | none | number of groups | 0 to 4294967295 |

`n`: the number of things, 0 to 65535. `k`: the number of groups, a whole number. When k is more than n, the answer is 0.

**Result:** `ulong`. Unit: none. The Stirling number of the second kind S(n, k).

**Errors:** `n` is more than 65535 (invalid input), or the exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It updates a narrow band of values with an exact sum for each group.

### `Stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Call:** `public static ulong Stirling1(uint n, uint k)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint` | none | number of things | 0 to 65535 |
| `k` | `uint` | none | number of cycles | 0 to 4294967295 |

`n`: the number of things, 0 to 65535. `k`: the number of cycles, a whole number. When k is more than n, the answer is 0.

**Result:** `ulong`. Unit: none. The unsigned Stirling number of the first kind c(n, k).

**Errors:** `n` is more than 65535 (invalid input), or the exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It updates a narrow band of values with an exact sum for each cycle.

**Example:**

```csharp
Console.WriteLine(Sequences.Binomial(12, 5));
Console.WriteLine(Sequences.Catalan(5));
Console.WriteLine(Sequences.Bell(5));
Console.WriteLine(Sequences.Stirling2(5, 2));
Console.WriteLine(Sequences.Stirling1(5, 2));
```

```text
792
42
52
15
50
```

#### Group: Factorials and figurate numbers

### `Factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Call:** `public static ulong Factorial(uint n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint` | none | index | 0 to 4294967295 |

`n`: a whole number from 0 up. 0! is 1. The last fit is 20! for `ulong`.

**Result:** `ulong`. Unit: none. n!

**Errors:** The exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

### `DoubleFactorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Call:** `public static ulong DoubleFactorial(uint n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint` | none | index | 0 to 4294967295 |

`n`: a whole number from 0 up. 0!! is 1.

**Result:** `ulong`. Unit: none. n!!

**Errors:** The exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It multiplies every second number with checked arithmetic.

### `Subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Call:** `public static ulong Subfactorial(uint n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint` | none | index | 0 to 4294967295 |

`n`: a whole number from 0 to 4294967295.

**Result:** `ulong`. Unit: none. The subfactorial !n.

**Errors:** The exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

### `Polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Call:** `public static ulong Polygonal(uint s, ulong n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint` | none | number of sides | 3 to 4294967295 |
| `n` | `ulong` | none | index | 0 to 2^64 - 1 |

`s`: the number of sides, 3 to 4294967295. `n`: the index, 0 to 2^64 - 1.

**Result:** `ulong`. Unit: none. The n-th s-gonal number.

**Errors:** `s` is less than 3 (invalid input), or the exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It uses the closed formula for the sum of an arithmetic series.

### `Pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Call:** `public static ulong Pyramidal(uint s, ulong n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint` | none | number of sides | 3 to 4294967295 |
| `n` | `ulong` | none | number of layers | 0 to 2^64 - 1 |

`s`: the number of sides, 3 to 4294967295. `n`: the number of layers, 0 to 2^64 - 1. Zero layers give 0.

**Result:** `ulong`. Unit: none. The s-gonal pyramidal number.

**Errors:** `s` is less than 3 (invalid input), or the exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It sums the polygon layers with an exact formula.

### `PolygonalIndex`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Call:** `public static ulong? PolygonalIndex(uint s, ulong x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint` | none | number of sides | 3 to 4294967295 |
| `x` | `ulong` | none | number to test | 0 to 2^64 - 1 |

`s`: the number of sides, 3 to 4294967295. `x`: the number to test, 0 to 2^64 - 1.

**Result:** `ulong?`. Unit: none. The value `n` when x is the n-th s-gonal number, and `null` otherwise.

**Errors:** `s` is less than 3 (invalid input). It throws `SequencesException`.

**Method:** It solves the polygon formula for n and checks the answer.

**Example:**

```csharp
Console.WriteLine(Sequences.Factorial(10));
Console.WriteLine(Sequences.DoubleFactorial(7));
Console.WriteLine(Sequences.Subfactorial(5));
Console.WriteLine(Sequences.Polygonal(3, 4));
Console.WriteLine(Sequences.Pyramidal(3, 4));
Console.WriteLine(Sequences.PolygonalIndex(3, 10));
```

```text
3628800
105
44
10
20
4
```

#### Group: Partitions

### `PartitionsInto`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Call:** `public static ulong[] PartitionsInto(int count)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `count` | `int` | none | number of terms | 0 to 417 |

`count`: the number of terms, so the largest n is `count` minus 1. At most 417 terms fit `ulong`.

**Result:** `ulong[]`. Unit: none. Place n of the result holds p(n), the number of partitions of n.

**Errors:** A term does not fit the output type. It throws `SequencesException`.

**Method:** It adds each part size in turn, with exact sums.

### `DistinctPartitionsInto`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Call:** `public static ulong[] DistinctPartitionsInto(int count)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `count` | `int` | none | number of terms | 0 up to what fits 64 bits |

`count`: the number of terms, a whole number. At most 792 terms fit `ulong`.

**Result:** `ulong[]`. Unit: none. Place n of the result holds q(n), the number of partitions of n into different parts.

**Errors:** A term does not fit the output type. It throws `SequencesException`.

**Method:** It adds each part size in turn, in reverse order, with exact sums.

**Example:**

```csharp
Console.WriteLine(string.Join(" ", Sequences.PartitionsInto(8)));
Console.WriteLine(string.Join(" ", Sequences.DistinctPartitionsInto(8)));
```

```text
1 1 2 3 5 7 11 15
1 1 1 2 2 3 4 5
```

#### Group: Prime numbers

### `IsPrime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Call:** `public static bool IsPrime(ulong n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `ulong` | none | number to test | 0 to 2^64 - 1 |

`n`: any `ulong` value. Numbers below 2 are not prime.

**Result:** `bool`. Unit: none. `true` or `false`. The answer is exact for every `ulong`.

**Errors:** It never fails.

**Method:** It uses a fixed test that is correct for every `ulong`. For an odd number it does the arithmetic in Montgomery form. On 64-bit primes it takes about one sixth of the time of the plain method. The answer is the same.

### `NextPrime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Call:** `public static ulong NextPrime(ulong n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `ulong` | none | start | 0 to 2^64 - 1 |

`n`: any `ulong` value. The answer is above n, also when n is prime.

**Result:** `ulong`. Unit: none. The smallest prime above n.

**Errors:** No larger prime fits `ulong`. The largest `ulong` prime is 18446744073709551557. It throws `SequencesException`.

**Method:** It tests n+1, n+2 and so on until it finds a prime.

### `PrevPrime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Call:** `public static ulong PrevPrime(ulong n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `ulong` | none | start | 0 to 2^64 - 1 |

`n`: a `ulong` value of at least 3.

**Result:** `ulong`. Unit: none. The largest prime below n.

**Errors:** `n` is 2 or less, because no prime exists below 2 (no value). It throws `SequencesException`.

**Method:** It tests n-1, n-2 and so on down until it finds a prime.

### `PrimesInto`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Call:** `public static ulong[] PrimesInto(int count)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `count` | `int` | none | number of primes | 0 or more |

`count`: the number of primes, a whole number. It is not a limit on their size. 0 is accepted.

**Result:** `ulong[]`. Unit: none. Place i of the result holds the (i+1)-th prime, so place 0 is 2. A count of 4 gives `[2, 3, 5, 7]`.

**Errors:** It never fails.

**Method:** A segmented sieve crosses out odd multiples in fixed blocks. It uses 16 KiB of segment flags and 4 KiB of base flags on the stack, plus a few counters. No heap allocation  is needed.

### `NthPrime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Call:** `public static ulong NthPrime(uint n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint` | none | place | 1 to 4294967295 |

`n`: the place, 1 to 4294967295.

**Result:** `ulong`. Unit: none. The n-th prime.

**Errors:** `n` is 0 (invalid input), or the prime does not fit `ulong`. It throws `SequencesException`.

**Method:** It counts primes with the same segmented sieve as [primes_into](#primes_into). Stack storage is fixed: 16 KiB of segment flags, 4 KiB of base flags, and a few counters. It needs no heap allocation .

**Example:**

```csharp
Console.WriteLine(Sequences.IsPrime(97));
Console.WriteLine(Sequences.NextPrime(100));
Console.WriteLine(Sequences.PrevPrime(100));
Console.WriteLine(string.Join(" ", Sequences.PrimesInto(4)));
Console.WriteLine(Sequences.NthPrime(10));
```

```text
True
101
97
2 3 5 7
29
```

#### Group: Divisor functions

### `Totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Call:** `public static ulong Totient(ulong n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `ulong` | none | number | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1. totient(1) is 1.

**Result:** `ulong`. Unit: none. Euler's totient of n.

**Errors:** `n` is 0 (invalid input). It throws `SequencesException`.

**Method:** It splits n into prime factors and applies the product formula.

### `Mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Call:** `public static int Mobius(ulong n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `ulong` | none | number | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1.

**Result:** `int`. Unit: none. The Moebius value: -1, 0 or 1.

**Errors:** `n` is 0 (invalid input). It throws `SequencesException`.

**Method:** It splits n into prime factors and looks at their powers.

### `DivisorCount`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Call:** `public static ulong DivisorCount(ulong n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `ulong` | none | number | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1.

**Result:** `ulong`. Unit: none. The number of divisors of n.

**Errors:** `n` is 0 (invalid input). It throws `SequencesException`.

**Method:** It splits n into prime factors and multiplies the powers plus 1.

### `DivisorSigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Call:** `public static ulong DivisorSigma(uint k, ulong n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `uint` | none | power | 0 to 4294967295 |
| `n` | `ulong` | none | number | 1 to 2^64 - 1 |

`k`: the power, 0 to 4294967295. `n`: 1 to 2^64 - 1.

**Result:** `ulong`. Unit: none. The sum of d to the power k, over all divisors d of n.

**Errors:** `n` is 0 (invalid input). Or the exact answer does not fit the output type (`ulong`). It throws `SequencesException`.

**Method:** It splits n into prime factors and multiplies the sum for each prime.

### `Omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Call:** `public static uint Omega(ulong n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `ulong` | none | number | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1.

**Result:** `uint`. Unit: none. The number of different prime factors.

**Errors:** `n` is 0 (invalid input). It throws `SequencesException`.

**Method:** It splits n into prime factors and counts them once each.

### `BigOmega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Call:** `public static uint BigOmega(ulong n)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `ulong` | none | number | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1.

**Result:** `uint`. Unit: none. The number of prime factors with repeats.

**Errors:** `n` is 0 (invalid input). It throws `SequencesException`.

**Method:** It splits n into prime factors and adds the powers.

**Example:**

```csharp
Console.WriteLine(Sequences.Totient(36));
Console.WriteLine(Sequences.Mobius(30));
Console.WriteLine(Sequences.DivisorCount(12));
Console.WriteLine(Sequences.DivisorSigma(1, 12));
Console.WriteLine(Sequences.Omega(12));
Console.WriteLine(Sequences.BigOmega(12));
```

```text
12
-1
6
28
2
3
```

#### Group: Transforms

### `BinomialTransform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Call:** `public static Int128[] BinomialTransform(ReadOnlySpan<Int128> a)`, or `Int128[] BinomialTransform(ReadOnlySpan<Int128> a, int outLen)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `ReadOnlySpan<Int128>` | none | input terms | at most 128 terms |
| `outLen` | `int` | none | length of the output (optional) | at least the length of `a` |

`a`: the input terms, at most 128 whole numbers (`Int128`).

**Result:** `Int128[]`. Unit: none. The result holds the transformed terms.

**Errors:** `a` has more than 128 terms, `outLen` is less than the length of `a`, or a value does not fit `Int128`. It throws `SequencesException`.

**Method:** It sums each term with its binomial weight, with checked arithmetic.

### `InverseBinomialTransform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Call:** `public static Int128[] InverseBinomialTransform(ReadOnlySpan<Int128> a)`, or `Int128[] InverseBinomialTransform(ReadOnlySpan<Int128> a, int outLen)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `ReadOnlySpan<Int128>` | none | input terms | at most 128 terms |
| `outLen` | `int` | none | length of the output (optional) | at least the length of `a` |

`a`: the input terms, at most 128 whole numbers (`Int128`).

**Result:** `Int128[]`. Unit: none. The result holds the original terms.

**Errors:** `a` has more than 128 terms, `outLen` is less than the length of `a`, or a value does not fit `Int128`. It throws `SequencesException`.

**Method:** It sums each term with its binomial weight and an alternating sign.

### `MobiusTransform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Call:** `public static Int128[] MobiusTransform(ReadOnlySpan<Int128> a)`, or `Int128[] MobiusTransform(ReadOnlySpan<Int128> a, int outLen)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `ReadOnlySpan<Int128>` | none | input terms | at most 128 terms |
| `outLen` | `int` | none | length of the output (optional) | at least the length of `a` |

`a`: the input terms, indexed from 1 (`a[0]` is the first term).

**Result:** `Int128[]`. Unit: none. The result holds the transformed terms.

**Errors:** `outLen` is less than the length of `a` (invalid input), or a value does not fit `Int128`. It throws `SequencesException`.

**Method:** It sums each term with the Moebius value of the quotient.

### `InverseMobiusTransform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Call:** `public static Int128[] InverseMobiusTransform(ReadOnlySpan<Int128> a)`, or `Int128[] InverseMobiusTransform(ReadOnlySpan<Int128> a, int outLen)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `ReadOnlySpan<Int128>` | none | input terms | at most 128 terms |
| `outLen` | `int` | none | length of the output (optional) | at least the length of `a` |

`a`: the input terms, indexed from 1.

**Result:** `Int128[]`. Unit: none. The result holds the summed terms.

**Errors:** `outLen` is less than the length of `a` (invalid input), or a value does not fit `Int128`. It throws `SequencesException`.

**Method:** It adds the terms at every divisor of each place.

### `EulerTransform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Call:** `public static Int128[] EulerTransform(ReadOnlySpan<Int128> a)`, or `Int128[] EulerTransform(ReadOnlySpan<Int128> a, int outLen, int workLen)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `ReadOnlySpan<Int128>` | none | input terms, indexed from 1 | at most 128 terms |
| `outLen` | `int` | none | length of the output (optional) | at least the length of `a` |
| `workLen` | `int` | none | length of the scratch buffer (optional) | at least the length of `a` |

`a`: the input terms, indexed from 1 (`a[0]` is the first term).  

**Result:** `Int128[]`. Unit: none. The first place of the result is the first term (index 1).

**Errors:** `outLen` or `workLen` is less than the length of `a` (invalid input), or a value does not fit `Int128`. It throws `SequencesException`.

**Method:** It builds the output with a sum over divisors and an exact division.

### `InverseEulerTransform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Call:** `public static Int128[] InverseEulerTransform(ReadOnlySpan<Int128> a)`, or `Int128[] InverseEulerTransform(ReadOnlySpan<Int128> a, int outLen, int workLen)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `ReadOnlySpan<Int128>` | none | input terms, indexed from 1 | at most 128 terms |
| `outLen` | `int` | none | length of the output (optional) | at least the length of `a` |
| `workLen` | `int` | none | length of the scratch buffer (optional) | at least the length of `a` |

`b`: the input terms, indexed from 1.  

**Result:** `Int128[]`. Unit: none. The first place of the result is the first recovered term (index 1).

**Errors:** `outLen` or `workLen` is less than the length of `b` (invalid input), or a value does not fit `Int128`. It throws `SequencesException`.

**Method:** It solves for each term in turn with exact arithmetic.

**Example:**

```csharp
Int128[] ones = { 1, 1, 1, 1 };
Console.WriteLine(string.Join(" ", Sequences.BinomialTransform(ones)));
Console.WriteLine(string.Join(" ", Sequences.EulerTransform(ones)));
```

```text
1 2 4 8
1 2 3 5
```

#### Group: Recurrences

### `BerlekampMassey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Call:** `public static ulong[] BerlekampMassey(ReadOnlySpan<ulong> seq, ulong p)`, or `ulong[] BerlekampMassey(ReadOnlySpan<ulong> seq, ulong p, int outLen, int workLen)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `ReadOnlySpan<ulong>` | none | terms | each below `p` |
| `p` | `ulong` | none | prime modulus | 2 to 2^64 - 1 |
| `outLen` | `int` | none | output length (optional) | at least the length of `seq` plus 1 |
| `workLen` | `int` | none | scratch length (optional) | at least 2 times the length of `seq`, plus 2 |

`seq`: the terms, each from 0 up to below `p`. `p`: a prime from 2 to 2^64 - 1.  

**Result:** `ulong[]`. Unit: none. The coefficients of the rule. The length of the array is the length L of the rule.

**Errors:** `p` is not prime, a term is `p` or more, or `outLen` or `workLen` is too small (invalid input). It throws `SequencesException`.

**Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

### `GuessLinearRecurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Call:** `public static Int128[]? GuessLinearRecurrence(ReadOnlySpan<Int128> seq)`, or `Int128[]? GuessLinearRecurrence(ReadOnlySpan<Int128> seq, int outLen, int workLen)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `ReadOnlySpan<Int128>` | none | terms | any length that the buffers fit |
| `outLen` | `int` | none | output length (optional) | at least the length of `seq` plus 1 |
| `workLen` | `int` | none | scratch length (optional) | at least 5 times the length of `seq`, plus 2 |

`seq`: the terms (`Int128`).  

**Result:** `Int128[]?`. Unit: none. An array of L coefficients when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of the result hold the coefficients. It gives `null` when no such rule exists.

**Errors:** `outLen` or `workLen` is too small (invalid input), or a step of the check does not fit `Int128`. It throws `SequencesException`.

**Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

### `LinearRecurrenceNth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Call:** `public static Int128 LinearRecurrenceNth(ReadOnlySpan<Int128> coeffs, ReadOnlySpan<Int128> init, ulong n)`, or the same with a last argument `int workLen`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `ReadOnlySpan<Int128>` | none | coefficients, previous term first | at least 1 |
| `init` | `ReadOnlySpan<Int128>` | none | first terms | as many as `coeffs` |
| `n` | `ulong` | none | index | 0 to 2^64 - 1 |
| `workLen` | `int` | none | scratch length (optional) | at least the length of `coeffs` |

`coeffs`: the coefficients, at least 1, with the one for the previous term first. `init`: the first terms, as many as `coeffs`. `n`: the index, from 0. It takes n steps, so a very large n is slow.

**Result:** `Int128`. Unit: none. The exact term a(n) as an `Int128`.

**Errors:** `coeffs` is empty, `init` has another length, `workLen` is too small, or a step does not fit `Int128`. It throws `SequencesException`.

**Method:** It runs the rule n times with checked arithmetic.

### `LinearRecurrenceNthMod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Call:** `public static ulong LinearRecurrenceNthMod(ReadOnlySpan<ulong> coeffs, ReadOnlySpan<ulong> init, ulong n, ulong p)`, or the same with a last argument `int workLen`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `ReadOnlySpan<ulong>` | none | coefficients | each below `p` |
| `init` | `ReadOnlySpan<ulong>` | none | first terms | as many as `coeffs`, each below `p` |
| `n` | `ulong` | none | index | 0 to 2^64 - 1 |
| `p` | `ulong` | none | modulus | 2 to 2^64 - 1 |
| `workLen` | `int` | none | scratch length (optional) | at least 4 times the length of `coeffs` |

`coeffs`: the coefficients, each below `p`. `init`: the first terms, each below `p`, as many as `coeffs`. `n`: the index, from 0. `p`: the modulus, 2 or more. 

**Result:** `ulong`. Unit: none. The term a(n) modulo `p`.

**Errors:** `p` is less than 2, `coeffs` is empty or has a value of `p` or more, `init` has another length or a value of `p` or more, or `workLen` is too small. It throws `SequencesException`.

**Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

**Example:**

```csharp
ulong[] seq = { 0, 1, 1, 2, 3, 5, 1, 6 };
Console.WriteLine(string.Join(" ", Sequences.BerlekampMassey(seq, 7)));
Int128[] big = { 1, 1, 2, 3, 5, 8, 13, 21 };
Console.WriteLine(string.Join(" ", Sequences.GuessLinearRecurrence(big)!));
Console.WriteLine(Sequences.LinearRecurrenceNth(new Int128[] { 1, 1 }, new Int128[] { 0, 1 }, 10));
Console.WriteLine(Sequences.LinearRecurrenceNthMod(new ulong[] { 1, 1 }, new ulong[] { 0, 1 }, 10, 7));
```

```text
1 1
1 1
55
6
```

## Named numbers

`Sequences` has the Motzkin, Schroeder, zigzag, Bernoulli and Genocchi numbers: `Motzkin`, `SchroederLarge`, `SchroederSmall`, `Zigzag` (each with a `U128` form that returns a `UInt128`, except `Zigzag` which has `ZigzagU128`), `ZigzagWorkLen`, `Bernoulli` and `Genocchi`. The methods make the work buffer for you. `Bernoulli` returns a tuple of a numerator (`Int128`) and a denominator (`UInt128`). A result that does not fit throws `SequencesException` with the kind `Overflow`.

## Prime counting, factoring and the abc quality

`Sequences.PrimeCount(ulong x)` gives the number of primes at most x; it makes the work buffer for you. `Sequences.PrimeCountWorkLen(ulong x)` gives the number of work entries the C function needs. `Sequences.Factor(ulong n)` gives the prime factors of n (at least 1) in ascending order as an array of `(ulong Prime, uint Exponent)`. `Sequences.Radical(ulong n)` gives the product of the distinct primes of n. `Sequences.AbcQuality(ulong a, ulong b, ulong c)` gives ln(c) / ln(radical(a b c)) as a `double`. An input that is not valid, or a result that does not fit, throws `SequencesException`.

Not in this language: `is_prime_u128` and `factor_u128`. Their C argument is a 128-bit integer passed by value. The .NET runtime does not marshal `UInt128` by value, and the layout differs between ABIs. Use the C library for them: `rm_sequences_is_prime_u128`, `rm_sequences_factor_u128`. The reason is also in docs/language-coverage.md.

## Errors

Every error is a `SequencesException`. Read `Kind` for the `ErrorKind`: `InvalidInput`, `Overflow`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`. `Reason` and `Field` give the detail.

## Release notes

### Unreleased

The page now gives plain words, the call and the errors for each function.
See the [full release notes](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-sequences/issues).

## Technical notes

This package wraps the C library with P/Invoke. It covers the 38 functions of the Rust crate and the named numbers.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
