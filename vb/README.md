# sequences for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sequences/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sequences/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sequences/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sequences/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-sequences/blob/main/blood/README.md)


Exact integer sequences for Visual Basic (VB.NET), over the RiceMath C library. Every result is exact; an overflow is a `SequencesException`.

This page is for VB.NET with .NET 10 or newer. A Visual Basic program calls the C# assembly `RiceMath.Sequences`; there is no second wrapper. VBA in Office is not covered. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md).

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
```

Add a project reference to `csharp/src/RiceMath.Sequences.csproj` in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="<path of the copy>/csharp/src/RiceMath.Sequences.csproj" />
</ItemGroup>
```

Set the environment variable `RICEMATH_SEQUENCES_LIB` to the full path of the C library you built. The file is `libricemath_sequences_capi.so` on Linux, `libricemath_sequences_capi.dylib` on macOS and `ricemath_sequences_capi.dll` on Windows.

## Example

```vb
Imports System
Imports RiceMath.Sequences

Module Program
    Sub Main()
        Console.WriteLine("Fibonacci(10) = " & Sequences.Fibonacci(10UI))
        Console.WriteLine("Totient(36) = " & Sequences.Totient(36UL))
        Console.WriteLine("Binomial(10, 3) = " & Sequences.Binomial(10UL, 3UL))
        Console.WriteLine("First primes: " & String.Join(" ", Sequences.PrimesInto(5)))
        Try
            Sequences.Totient(0UL)
        Catch ex As SequencesException
            Console.WriteLine("Error kind: " & ex.Kind.ToString())
            Console.WriteLine("Error field: " & ex.Field)
        End Try
    End Sub
End Module
```

Output:

```text
Fibonacci(10) = 55
Totient(36) = 12
Binomial(10, 3) = 120
First primes: 2 3 5 7 11
Error kind: InvalidInput
Error field: n
```

## How to read an error

Every error is a `SequencesException`. Read `Kind` for the `ErrorKind`: `InvalidInput`, `Overflow`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`. `Field` gives the name of the bad argument and `Reason` gives the detail. An overflow throws; it never gives a wrong number.

```vb
Try
    Sequences.Totient(0UL)
Catch ex As SequencesException
    Console.WriteLine(ex.Kind.ToString() & " " & ex.Field)
End Try
```

This library has no call that gives a result with a standard deviation.

## Numbers

`ULong` is an unsigned 64-bit number and `UInteger` is an unsigned 32-bit number. Write a literal with a suffix: `10UI` and `36UL`. `Int128` and `UInt128` are the 128-bit .NET types. A function that finds no match returns `Nothing`.

## Functions

The table has one line for each function. All inputs and outputs have no physical unit. The sections below use the words of the C# page.

| Function | Call | What it does |
| --- | --- | --- |
| `Fibonacci` | `Function Fibonacci(n As UInteger) As ULong` | Tells you the n-th Fibonacci number. |
| `Lucas` | `Function Lucas(n As UInteger) As ULong` | Tells you the n-th Lucas number. |
| `FibonacciInto` | `Function FibonacciInto(count As Integer) As ULong()` | Fills a list with the first Fibonacci numbers. |
| `FibonacciIndex` | `Function FibonacciIndex(x As UInt128) As UInteger?` | Tells you if a number is a Fibonacci number, and which one. |
| `Binomial` | `Function Binomial(n As ULong, k As ULong) As ULong` | Tells you how many ways exist to pick k things from n things when the order does not matter. |
| `Catalan` | `Function Catalan(n As UInteger) As ULong` | Tells you the n-th Catalan number. |
| `Bell` | `Function Bell(n As UInteger) As ULong` | Tells you how many ways exist to split a set of n things into groups. |
| `Stirling2` | `Function Stirling2(n As UInteger, k As UInteger) As ULong` | Tells you how many ways exist to split n things into exactly k non-empty groups. |
| `Stirling1` | `Function Stirling1(n As UInteger, k As UInteger) As ULong` | Tells you how many ways exist to seat n people at k round tables. |
| `Factorial` | `Function Factorial(n As UInteger) As ULong` | Tells you the product of all whole numbers from 1 up to n. |
| `DoubleFactorial` | `Function DoubleFactorial(n As UInteger) As ULong` | Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. |
| `Subfactorial` | `Function Subfactorial(n As UInteger) As ULong` | Tells you how many ways exist to put n things in a new order so that none stays in its old place. |
| `Polygonal` | `Function Polygonal(s As UInteger, n As ULong) As ULong` | Tells you the n-th number of a polygon family. |
| `Pyramidal` | `Function Pyramidal(s As UInteger, n As ULong) As ULong` | Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. |
| `PolygonalIndex` | `Function PolygonalIndex(s As UInteger, x As ULong) As ULong?` | Tells you if a number is a polygon number for a given number of sides, and which one. |
| `PartitionsInto` | `Function PartitionsInto(count As Integer) As ULong()` | Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. |
| `DistinctPartitionsInto` | `Function DistinctPartitionsInto(count As Integer) As ULong()` | Fills a list with the number of ways to write each whole number as a sum of different whole numbers. |
| `IsPrime` | `Function IsPrime(n As ULong) As Boolean` | Tells you if a number is prime. |
| `NextPrime` | `Function NextPrime(n As ULong) As ULong` | Tells you the first prime above a number. |
| `PrevPrime` | `Function PrevPrime(n As ULong) As ULong` | Tells you the last prime below a number. |
| `PrimesInto` | `Function PrimesInto(count As Integer) As ULong()` | Fills a list with the first primes in order. |
| `NthPrime` | `Function NthPrime(n As UInteger) As ULong` | Tells you the n-th prime. |
| `Totient` | `Function Totient(n As ULong) As ULong` | Tells you how many numbers from 1 to n share no factor with n. |
| `Mobius` | `Function Mobius(n As ULong) As Integer` | Tells you 0 if a square divides n. |
| `DivisorCount` | `Function DivisorCount(n As ULong) As ULong` | Tells you how many numbers divide n with no remainder. |
| `DivisorSigma` | `Function DivisorSigma(k As UInteger, n As ULong) As ULong` | Tells you the sum of the k-th powers of all divisors of n. |
| `Omega` | `Function Omega(n As ULong) As UInteger` | Tells you how many different primes divide n. |
| `BigOmega` | `Function BigOmega(n As ULong) As UInteger` | Tells you how many prime factors n has when you count repeats. |
| `BinomialTransform` | `Function BinomialTransform(a As Int128()) As Int128()` | Turns one list of numbers into another with binomial weights. |
| `InverseBinomialTransform` | `Function InverseBinomialTransform(a As Int128()) As Int128()` | Undoes the binomial transform. |
| `MobiusTransform` | `Function MobiusTransform(a As Int128()) As Int128()` | Turns a list into a new list by a signed sum over the divisors of each place. |
| `InverseMobiusTransform` | `Function InverseMobiusTransform(a As Int128()) As Int128()` | Turns a list into a new list by adding the terms at the divisors of each place. |
| `EulerTransform` | `Function EulerTransform(a As Int128()) As Int128()` | Turns a list of counts into the list of counts of the whole. |
| `InverseEulerTransform` | `Function InverseEulerTransform(a As Int128()) As Int128()` | Undoes the Euler transform. |
| `BerlekampMassey` | `Function BerlekampMassey(seq As ULong(), p As ULong) As ULong()` | Finds the shortest rule that makes a list of remainders. |
| `GuessLinearRecurrence` | `Function GuessLinearRecurrence(seq As Int128()) As Int128()?` | Guesses a rule with whole-number coefficients that makes a list of whole numbers. |
| `LinearRecurrenceNth` | `Function LinearRecurrenceNth(coeffs As Int128(), init As Int128(), n As ULong) As Int128` | Tells you the n-th term of a sequence that follows a rule on its earlier terms. |
| `LinearRecurrenceNthMod` | `Function LinearRecurrenceNthMod(coeffs As ULong(), init As ULong(), n As ULong, p As ULong) As ULong` | Tells you the remainder of the n-th term of a sequence that follows a rule. |

### `Fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Call:** `Function Fibonacci(n As UInteger) As ULong`.

### `Lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Call:** `Function Lucas(n As UInteger) As ULong`.

### `FibonacciInto`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Call:** `Function FibonacciInto(count As Integer) As ULong()`.

### `FibonacciIndex`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Call:** `Function FibonacciIndex(x As UInt128) As UInteger?`.

### `Binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Call:** `Function Binomial(n As ULong, k As ULong) As ULong`.

### `Catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Call:** `Function Catalan(n As UInteger) As ULong`.

### `Bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Call:** `Function Bell(n As UInteger) As ULong`.

### `Stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Call:** `Function Stirling2(n As UInteger, k As UInteger) As ULong`.

### `Stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Call:** `Function Stirling1(n As UInteger, k As UInteger) As ULong`.

### `Factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Call:** `Function Factorial(n As UInteger) As ULong`.

### `DoubleFactorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Call:** `Function DoubleFactorial(n As UInteger) As ULong`.

### `Subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Call:** `Function Subfactorial(n As UInteger) As ULong`.

### `Polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Call:** `Function Polygonal(s As UInteger, n As ULong) As ULong`.

### `Pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Call:** `Function Pyramidal(s As UInteger, n As ULong) As ULong`.

### `PolygonalIndex`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Call:** `Function PolygonalIndex(s As UInteger, x As ULong) As ULong?`.

### `PartitionsInto`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Call:** `Function PartitionsInto(count As Integer) As ULong()`.

### `DistinctPartitionsInto`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Call:** `Function DistinctPartitionsInto(count As Integer) As ULong()`.

### `IsPrime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Call:** `Function IsPrime(n As ULong) As Boolean`.

### `NextPrime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Call:** `Function NextPrime(n As ULong) As ULong`.

### `PrevPrime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Call:** `Function PrevPrime(n As ULong) As ULong`.

### `PrimesInto`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Call:** `Function PrimesInto(count As Integer) As ULong()`.

### `NthPrime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Call:** `Function NthPrime(n As UInteger) As ULong`.

### `Totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Call:** `Function Totient(n As ULong) As ULong`.

### `Mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Call:** `Function Mobius(n As ULong) As Integer`.

### `DivisorCount`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Call:** `Function DivisorCount(n As ULong) As ULong`.

### `DivisorSigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Call:** `Function DivisorSigma(k As UInteger, n As ULong) As ULong`.

### `Omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Call:** `Function Omega(n As ULong) As UInteger`.

### `BigOmega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Call:** `Function BigOmega(n As ULong) As UInteger`.

### `BinomialTransform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Call:** `Function BinomialTransform(a As Int128()) As Int128()`; a longer form with the sizes of the work buffers also exists.

### `InverseBinomialTransform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Call:** `Function InverseBinomialTransform(a As Int128()) As Int128()`; a longer form with the sizes of the work buffers also exists.

### `MobiusTransform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Call:** `Function MobiusTransform(a As Int128()) As Int128()`; a longer form with the sizes of the work buffers also exists.

### `InverseMobiusTransform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Call:** `Function InverseMobiusTransform(a As Int128()) As Int128()`; a longer form with the sizes of the work buffers also exists.

### `EulerTransform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Call:** `Function EulerTransform(a As Int128()) As Int128()`; a longer form with the sizes of the work buffers also exists.

### `InverseEulerTransform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Call:** `Function InverseEulerTransform(a As Int128()) As Int128()`; a longer form with the sizes of the work buffers also exists.

### `BerlekampMassey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Call:** `Function BerlekampMassey(seq As ULong(), p As ULong) As ULong()`; a longer form with the sizes of the work buffers also exists.

### `GuessLinearRecurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Call:** `Function GuessLinearRecurrence(seq As Int128()) As Int128()?`; a longer form with the sizes of the work buffers also exists.

### `LinearRecurrenceNth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Call:** `Function LinearRecurrenceNth(coeffs As Int128(), init As Int128(), n As ULong) As Int128`; a longer form with the sizes of the work buffers also exists.

### `LinearRecurrenceNthMod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Call:** `Function LinearRecurrenceNthMod(coeffs As ULong(), init As ULong(), n As ULong, p As ULong) As ULong`; a longer form with the sizes of the work buffers also exists.

## Named numbers

The Motzkin, Schroeder, zigzag, Bernoulli and Genocchi numbers are in the C# class too. See the page [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md).

## Functions not offered yet

The C library has the prime count. This package does not wrap it. Use the C library for it.

Not in this language: `prime_count`, `prime_count_work_len`.

The C library also has the factor and wide-prime functions. This package does not wrap them. Use the C library for them.

Not in this language: `is_prime_u128`, `factor`, `factor_u128`, `radical`, `abc_quality`.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
