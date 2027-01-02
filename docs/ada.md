# Ada package ricemath_sequences

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sequences/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sequences/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sequences/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sequences/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-sequences/blob/main/blood/README.md)

## In plain words

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds. If an answer is too big for the number type, the library returns an error and not a wrong number.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

The Ada package is a native Ada 2022 port. It has no allocation and no dependency. The numbers are the same as in the Rust library.

## Install

Install the package with:

```sh
alr with ricemath_sequences
```

If the registry does not have this version, build it from the source. Use a copy of this repository. Make the copy:

```sh
git clone https://github.com/ricemath/ricemath-sequences
```

Then add the crate from the copy to your Alire project. Use the crate name in `ada/alire.toml` and the path of the copy:

```sh
alr with ricemath_sequences --use=<path of the copy>/ada
```

Or add the project file to your own project file and build with `gprbuild`:

```ada
with "ricemath-sequences/ada/ricemath_sequences.gpr";
```

You need a GNAT compiler that supports Ada 2022 (GNAT 14 or newer) and `gprbuild`.

## Types

All values are exact whole numbers. There are no physical units: every input and output is a count, an index, a term or a remainder.

| Type | Package | Meaning |
|---|---|---|
| `U32` | `Ricemath_Sequences.Combinatorial` | modular type, 0 to 2**32 - 1 |
| `U64`, `U128` | `Ricemath_Sequences.Integers` | modular types, 0 to 2**64 - 1 and 0 to 2**128 - 1 |
| `I128` | `Ricemath_Sequences.Euler_Transform` | signed type, -2**127 to 2**127 - 1 |
| `U64_Array` | `Ricemath_Sequences.Integers` | array of `U64`, from index 1 |
| `I128_Array` | `Ricemath_Sequences.Euler_Transform` | array of `I128`, from index 1 |
| `U128_Array` | `Ricemath_Sequences.Fibonacci` | array of `U128`, from index 1 |

A function does not raise an exception for a bad input or for an overflow. It returns a result record. The record has a discriminant, `Ok` (or `Found`). When it is False, the field `Failure` holds an `Error`. A buffer function (a function with a buffer that you give) returns a `Status`.

## Errors

`Ricemath_Sequences.Error` has three kinds. The text of `Message (Failure)` is the same as in Rust.

| Kind | Text | Meaning |
|---|---|---|
| `Invalid_Input` | `invalid input {name}: {reason}` | the argument `name` is refused |
| `Overflow` | `overflow: {reason}` | the exact answer does not fit the type |
| `No_Value` | `no value: {reason}` | no answer exists |

Braces stand for the real text. The library checks the arguments in a fixed order. The order is in the comments of the package specifications in `ada/src/`.

Check the result like this:

```ada
Ways : constant Count_Result := Binomial (12, 5);
...
if Ways.Ok then
   --  use Ways.Value
else
   --  use Message (Ways.Failure)
end if;
```

## Functions

Each section gives the call, the types, the limits, the result, the errors and a small example. The buffers use index 1 as the first place. All buffers that you give must be separate. The transform functions need arrays that start at index 1.

### Bell

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Ada call:** `Ricemath_Sequences.Combinatorial.Bell (N)`

**Parameters:** `N : U32`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Overflow` when N is 64 or more.

**Example:** `Bell (5)` gives 52.

### Berlekamp_Massey

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Ada call:** `Ricemath_Sequences.Berlekamp_Massey.Berlekamp_Massey (Seq, P, Out_C, Work)`

**Parameters:** `Seq : U64_Array`, terms below P. `P : U64`, a prime. `Out_C : in out U64_Array`, at least as long as `Seq`. `Work : in out U64_Array`, at least 2 times the length of `Seq`, plus 2.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Length_Result`. `Length` is L, and `Out_C (1 .. L)` holds the coefficients.

**It fails when:** `Invalid_Input` named p, seq, out or work.

**Example:** The terms 0, 1, 1, 2, 3, 5, 1 with P = 7 give L = 2 and the coefficients 1, 1.

### Big_Omega

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Ada call:** `Ricemath_Sequences.Arithmetic.Big_Omega (N)`

**Parameters:** `N : U64`, from 1. `Big_Omega (1)` is 0.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Invalid_Input` named n when N = 0.

**Example:** `Big_Omega (12)` gives 3.

### Binomial

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Ada call:** `Ricemath_Sequences.Combinatorial.Binomial (N, K)`

**Parameters:** `N, K : U64`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Overflow` when the number does not fit `U128`. The result is 0 when K is above N.

**Example:** `Binomial (12, 5)` gives 792.

### Binomial_Transform

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Ada call:** `Ricemath_Sequences.Transform.Binomial_Transform (A, Output)`

**Parameters:** `A, Output : I128_Array`, both from index 1. `A (1)` is a(0).

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Status`.

**It fails when:** `Invalid_Input` when A has more than 128 terms or `Output` is too short. `Overflow` at the first step that does not fit `I128`.

**Example:** The input 1, 1, 1 gives 1, 2, 4.

### Catalan

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Ada call:** `Ricemath_Sequences.Combinatorial.Catalan (N)`

**Parameters:** `N : U32`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Overflow` when N is above 1000 or the number does not fit `U128`.

**Example:** `Catalan (5)` gives 42.

### Distinct_Partitions_Into

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Ada call:** `Ricemath_Sequences.Partitions.Distinct_Partitions_Into (Output)`

**Parameters:** `Output : in out T_Array`. The unit is generic, as for `Partitions_Into`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Status`. `Output (1)` holds q(0).

**It fails when:** `Overflow` when a term does not fit the type.

**Example:** An `Output` of 6 places gets 1, 1, 1, 2, 2, 3.

### Divisor_Count

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Ada call:** `Ricemath_Sequences.Arithmetic.Divisor_Count (N)`

**Parameters:** `N : U64`, from 1.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Invalid_Input` named n when N = 0.

**Example:** `Divisor_Count (12)` gives 6.

### Divisor_Sigma

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Ada call:** `Ricemath_Sequences.Arithmetic.Divisor_Sigma (K, N)`

**Parameters:** `K : U32`, the exponent. `N : U64`, from 1.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Invalid_Input` named n when N = 0. `Overflow` when the sum does not fit `U128`.

**Example:** `Divisor_Sigma (1, 12)` gives 28.

### Double_Factorial

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Ada call:** `Ricemath_Sequences.Elementary.Double_Factorial (N)`

**Parameters:** `N : U32`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Overflow` when the number does not fit `U128`.

**Example:** `Double_Factorial (7)` gives 105.

### Euler_Transform

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Ada call:** `Ricemath_Sequences.Euler_Transform.Euler_Transform (A, Output, Work)`

**Parameters:** `A, Output, Work : I128_Array`, all from index 1. `Work` is a scratch buffer as long as `A`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Status`.

**It fails when:** `Invalid_Input` when `Output` or `Work` is too short. `Overflow` at the first step that does not fit `I128`.

**Example:** The input 1, 1, 1, 1 gives 1, 2, 3, 5.

### Factorial

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Ada call:** `Ricemath_Sequences.Elementary.Factorial (N)`

**Parameters:** `N : U32`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Overflow` when N is above 34.

**Example:** `Factorial (5)` gives 120.

### Fibonacci

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Ada call:** `Ricemath_Sequences.Fibonacci.Fibonacci (N)`

**Parameters:** `N : U32`, the index from 0.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`: `Value` is an `U128`.

**It fails when:** `Overflow` when N is above 186.

**Example:** `Fibonacci (10)` gives 55.

### Fibonacci_Index

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Ada call:** `Ricemath_Sequences.Fibonacci.Fibonacci_Index (X)`

**Parameters:** `X : U128`, the number to test.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Index_Result`. `Found` is True when X is a Fibonacci number, and `Index` is N.

**It fails when:** It never fails.

**Example:** `Fibonacci_Index (55)` gives `Found` and `Index` 10.

### Fibonacci_Into

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Ada call:** `Ricemath_Sequences.Fibonacci.Fibonacci_Into (Output)`

**Parameters:** `Output : in out U128_Array`. Its length is the number of terms.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Fill_Result`. `Output (1)` holds F(0).

**It fails when:** `Overflow` when a term does not fit `U128`. `Output` is then unspecified.

**Example:** An `Output` of 8 places gets 0, 1, 1, 2, 3, 5, 8, 13.

### Guess_Linear_Recurrence

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Ada call:** `Ricemath_Sequences.Guess.Guess_Linear_Recurrence (Seq, Out_C, Work)`

**Parameters:** `Seq, Out_C : I128_Array`. `Work : in out U64_Array`, at least 5 times the length of `Seq`, plus 2.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Guess_Result`. When `Ok`, `Found` tells if a rule exists, and `Length` is L.

**It fails when:** `Invalid_Input` named out or work. `Overflow` when a step of the check does not fit `I128`.

**Example:** The terms 1, 2, 4, 8, 16, 32 give L = 1 and the coefficient 2.

### Inverse_Binomial_Transform

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Ada call:** `Ricemath_Sequences.Transform.Inverse_Binomial_Transform (A, Output)`

**Parameters:** `A, Output : I128_Array`, both from index 1.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Status`.

**It fails when:** The errors of `Binomial_Transform`.

**Example:** The input 1, 2, 4 gives 1, 1, 1.

### Inverse_Euler_Transform

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Ada call:** `Ricemath_Sequences.Euler_Transform.Inverse_Euler_Transform (B, Output, Work)`

**Parameters:** `B, Output, Work : I128_Array`, all from index 1.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Status`.

**It fails when:** The errors of `Euler_Transform`.

**Example:** The input 1, 2, 3, 5 gives 1, 1, 1, 1.

### Inverse_Mobius_Transform

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Ada call:** `Ricemath_Sequences.Transform.Inverse_Mobius_Transform (A, Output)`

**Parameters:** `A, Output : I128_Array`, both from index 1.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Status`.

**It fails when:** The errors of `Mobius_Transform`.

**Example:** The input 1, 1, 1, 1 gives 1, 2, 2, 3.

### Is_Prime

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Ada call:** `Ricemath_Sequences.Primes.Is_Prime (N)`

**Parameters:** `N : U64`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Boolean`.

**It fails when:** It never fails.

**Example:** `Is_Prime (97)` is True.

### Is_Prime_U128

**In plain words:** Tells you if a number up to 128 bits is prime. Use it for numbers too large for `Is_Prime`.

**Ada call:** `Ricemath_Sequences.Factorization.Is_Prime_U128 (N)`

**Parameters:** `N : U128`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Prime_Test`: `Composite`, `Prime` or `Probable_Prime`. Below 2**64 the answer is exact. Above, `Composite` is exact and `Probable_Prime` is the Baillie-PSW answer: no composite that passes is known, but there is no proof.

**It fails when:** It never fails.

**Example:** `Is_Prime_U128 (2**127 - 1)` is `Probable_Prime`.

### Factor

**In plain words:** Splits a number into its primes. Use it to see what a number is made of.

**Ada call:** `Ricemath_Sequences.Factorization.Factor (N, Output)`

**Parameters:** `N : U64`. `Output : in out Prime_Power_64_Array`, 15 entries are always enough.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Factor_Result`. `Count` is the number of pairs (`Prime`, `Exponent`) written to `Output`, in rising prime order. `Factor (1, Output)` gives 0.

**It fails when:** `Invalid_Input` named n for N = 0. `Invalid_Input` named out when `Output` is too short.

**Example:** `Factor (360, Output)` gives 3 pairs: (2, 3), (3, 2), (5, 1).

### Factor_U128

**In plain words:** Splits a number up to 128 bits into its primes, with a limit on the work. Use it when `Factor` is too small.

**Ada call:** `Ricemath_Sequences.Factorization.Factor_U128 (N, Max_Steps, Output)`

**Parameters:** `N : U128`. `Max_Steps : U64`, the limit of the steps of the rho method. `Output : in out Prime_Power_128_Array`, 26 entries are always enough.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Factor_128_Result`. `Count` is the number of pairs written. `Rest` is the part of N that is not split (1 when complete). Factors above 2**64 are probable primes.

**It fails when:** `Invalid_Input` named n for N = 0. `Invalid_Input` named out when `Output` is too short.

**Example:** `Factor_U128 (2**100, 1000, Output)` gives 1 pair (2, 100) and `Rest` 1.

### Radical

**In plain words:** Gives the product of the different primes of a number. Use it in the abc conjecture.

**Ada call:** `Ricemath_Sequences.Factorization.Radical (N)`

**Parameters:** `N : U64`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Radical_Result`. `Value` is a `U64`, at most N.

**It fails when:** `Invalid_Input` named n for N = 0.

**Example:** `Radical (360)` is 30.

### Abc_Quality

**In plain words:** Rates a triple a + b = c by how small its radical is. Use it to find good abc triples.

**Ada call:** `Ricemath_Sequences.Factorization.Abc_Quality (A, B, C)`

**Parameters:** `A, B, C : U64`. A and B are at least 1 and coprime, and C = A + B.

**Units:** none. The result is dimensionless.

**Result:** `Long_Float_Results.Result`. `Value` is ln C / (ln rad A + ln rad B + ln rad C), within a few ulp.

**It fails when:** `Invalid_Input` named a or b for 0, named c when C is not A + B, named b when A and B share a factor. `Overflow` when A + B does not fit `U64`.

**Example:** `Abc_Quality (2, 59049 * 109, 6436343)` is 1.62991168413 within 1e-10.

### Linear_Recurrence_Nth

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Ada call:** `Ricemath_Sequences.Linear_Recurrence.Linear_Recurrence_Nth (Coeffs, Init, N, Work)`

**Parameters:** `Coeffs, Init, Work : I128_Array`. `N : U64`, the index from 0. `Work` is at least as long as `Coeffs`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Term_Result`. `Value` is an `I128`.

**It fails when:** `Invalid_Input` named coeffs, init or work. `Overflow` when a step does not fit `I128`.

**Example:** The coefficients 1, 1 and the start 0, 1 give a(10) = 55.

### Linear_Recurrence_Nth_Mod

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Ada call:** `Ricemath_Sequences.Linear_Recurrence.Linear_Recurrence_Nth_Mod (Coeffs, Init, N, P, Work)`

**Parameters:** `Coeffs, Init, Work : U64_Array`. `N : U64`. `P : U64`, 2 or more. `Work` is at least 4 times the length of `Coeffs`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Mod_Result`. `Value` is below P.

**It fails when:** `Invalid_Input` named p, coeffs, init or work.

**Example:** The coefficients 1, 1, the start 0, 1, N = 10 and P = 7 give 6.

### Lucas

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Ada call:** `Ricemath_Sequences.Fibonacci.Lucas (N)`

**Parameters:** `N : U32`, the index from 0.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Overflow` when L(N) does not fit `U128`.

**Example:** `Lucas (10)` gives 123.

### Mobius

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Ada call:** `Ricemath_Sequences.Arithmetic.Mobius (N)`

**Parameters:** `N : U64`, from 1.

**Units:** none. The value is -1, 0 or 1.

**Result:** `Mobius_Result`. Its `Value` is an `Integer` in the range -1 to 1.

**It fails when:** `Invalid_Input` named n when N = 0.

**Example:** `Mobius (30)` gives -1.

### Mobius_Transform

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Ada call:** `Ricemath_Sequences.Transform.Mobius_Transform (A, Output)`

**Parameters:** `A, Output : I128_Array`, both from index 1. `A (1)` is a(1).

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Status`.

**It fails when:** `Invalid_Input` when `Output` is too short. `Overflow` at the first step that does not fit `I128`.

**Example:** The input 1, 2, 3, 4 gives 1, 1, 2, 2.

### Next_Prime

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Ada call:** `Ricemath_Sequences.Primes.Next_Prime (N)`

**Parameters:** `N : U64`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Prime_Result`. `Value` is a `U64`.

**It fails when:** `Overflow` when no prime above N fits `U64`.

**Example:** `Next_Prime (100)` gives 101.

### Nth_Prime

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Ada call:** `Ricemath_Sequences.Primes.Nth_Prime (N)`

**Parameters:** `N : U32`, counted from 1.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Prime_Result`.

**It fails when:** `Invalid_Input` for N = 0. `Overflow` when the walk passes the `U64` range.

**Example:** `Nth_Prime (10)` gives 29.

### Omega

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Ada call:** `Ricemath_Sequences.Arithmetic.Omega (N)`

**Parameters:** `N : U64`, from 1. `Omega (1)` is 0.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Invalid_Input` named n when N = 0.

**Example:** `Omega (12)` gives 2.

### Partitions_Into

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Ada call:** `Ricemath_Sequences.Partitions.Partitions_Into (Output)`

**Parameters:** `Output : in out T_Array`. The unit is generic: make it with `U64` or `U128` and its array type.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Status`. `Output (1)` holds p(0).

**It fails when:** `Overflow` when a term does not fit the type. An empty `Output` succeeds.

**Example:** An `Output` of 6 places gets 1, 1, 2, 3, 5, 7.

### Polygonal

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Ada call:** `Ricemath_Sequences.Elementary.Polygonal (S, N)`

**Parameters:** `S : U32`, the number of sides. `N : U64`, the index.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Invalid_Input` when S is below 3. `Overflow` when the number does not fit `U128`.

**Example:** `Polygonal (4, 3)` gives 9.

### Polygonal_Index

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Ada call:** `Ricemath_Sequences.Elementary.Polygonal_Index (S, X)`

**Parameters:** `S : U32`, the number of sides. `X : U64`, the number to test.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Index_Result`. When `Ok`, `Found` tells if X is a polygonal number and `Index` is N.

**It fails when:** `Invalid_Input` when S is below 3.

**Example:** `Polygonal_Index (4, 9)` gives `Found` and `Index` 3.

### Prev_Prime

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Ada call:** `Ricemath_Sequences.Primes.Prev_Prime (N)`

**Parameters:** `N : U64`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Prime_Result`.

**It fails when:** `No_Value` when N is 2 or less.

**Example:** `Prev_Prime (100)` gives 97.

### Primes_Into

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Ada call:** `Ricemath_Sequences.Primes.Primes_Into (Output)`

**Parameters:** `Output : in out U64_Array`. Its length is the number of primes.

**Units:** none. All values are dimensionless whole numbers.

**Result:** It is a procedure. `Output (1)` holds 2.

**It fails when:** It never fails.

**Example:** An `Output` of 5 places gets 2, 3, 5, 7, 11.

### Pyramidal

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Ada call:** `Ricemath_Sequences.Elementary.Pyramidal (S, N)`

**Parameters:** `S : U32`, the number of sides. `N : U64`, the number of layers.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Invalid_Input` when S is below 3. `Overflow` when the number does not fit `U128`.

**Example:** `Pyramidal (4, 3)` gives 14.

### Stirling1

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Ada call:** `Ricemath_Sequences.Combinatorial.Stirling1 (N, K)`

**Parameters:** `N, K : U32`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`. The number is unsigned.

**It fails when:** `Invalid_Input` for N above 65535. `Overflow` when N - K is 35 or more, or the number does not fit `U128`.

**Example:** `Stirling1 (5, 2)` gives 50.

### Stirling2

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Ada call:** `Ricemath_Sequences.Combinatorial.Stirling2 (N, K)`

**Parameters:** `N, K : U32`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Invalid_Input` for N above 65535. `Overflow` when N - K is 128 or more, or the number does not fit `U128`.

**Example:** `Stirling2 (5, 2)` gives 15.

### Subfactorial

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Ada call:** `Ricemath_Sequences.Elementary.Subfactorial (N)`

**Parameters:** `N : U32`.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Overflow` when the number does not fit `U128`.

**Example:** `Subfactorial (5)` gives 44.

### Totient

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Ada call:** `Ricemath_Sequences.Arithmetic.Totient (N)`

**Parameters:** `N : U64`, from 1.

**Units:** none. All values are dimensionless whole numbers.

**Result:** `Count_Result`.

**It fails when:** `Invalid_Input` named n when N = 0.

**Example:** `Totient (12)` gives 4.

### Named numbers and the prime count

These functions are in the packages `Ricemath_Sequences.Named_Numbers` and `Ricemath_Sequences.Primes`. All values are exact whole numbers with no unit. The plain call comes first.

- `Motzkin (N)`, `Schroeder_Large (N)` and `Schroeder_Small (N)` take `N : U32` and give a `Count_Result`. `Motzkin (5)` gives 21.
- `Zigzag_Work_Len (N)` gives the number of `U128` entries (not bytes) that `Work` needs: 2 (N + 1). `Prime_Count_Work_Len (X)` gives the number of `U64` entries for `Prime_Count`: 2 (floor(sqrt(X)) + 1).
- `Zigzag (N, Work)` gives the Euler zigzag number as a `Count_Result`. `Zigzag (5, Work)` gives 16.
- `Bernoulli (N, Work)` gives a `Fraction_Result`: a reduced fraction (`Numerator : I128`, `Denominator : U128`, positive). `Genocchi (N, Work)` gives a `Signed_Result` (`Value : I128`). Both work to N = 38.
- `Prime_Count (X, Work)` gives a `Prime_Result`: the number of primes up to X. `Prime_Count (100, Work)` gives 25.

**It fails when:** `Overflow` when the result or a step does not fit. `Invalid_Input` with the name `work` when `Work` is too short. The result record carries the error; no exception crosses the call.

The tests are in `ada/tests/src/named_tests.adb`: they replay `tests/generated/named_numbers.tsv` and test one invalid input.

## Example

The program below is `ada/examples/example.adb`. `Example_Main` in the same folder prints its lines. The tests check that this code and the output below equal the files.

```ada
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Sequences;               use Ricemath_Sequences;
with Ricemath_Sequences.Combinatorial; use Ricemath_Sequences.Combinatorial;
with Ricemath_Sequences.Elementary;
with Ricemath_Sequences.Integers;      use Ricemath_Sequences.Integers;
with Ricemath_Sequences.Primes;

package body Example is

   function Image (Value : U128) return String
   is (Ada.Strings.Fixed.Trim (U128'Image (Value), Ada.Strings.Left));

   procedure Run (Put : not null Line_Writer) is
      Ways  : constant Count_Result := Binomial (12, 5);
      Prime : constant Primes.Prime_Result := Primes.Next_Prime (100);
      Big   : constant Count_Result := Elementary.Factorial (35);
   begin
      if Ways.Ok then
         Put ("binomial (12, 5) = " & Image (Ways.Value));
      end if;
      if Prime.Ok then
         Put
           ("next prime after 100 = "
            & Ada.Strings.Fixed.Trim (U64'Image (Prime.Value), Ada.Strings.Left));
      end if;
      if not Big.Ok then
         Put ("factorial (35) fails");
         Put (Message (Big.Failure));
      end if;
   end Run;

end Example;
```

Output:

```text
binomial (12, 5) = 792
next prime after 100 = 101
factorial (35) fails
overflow: the term does not fit the output type
```

## Release notes

- 0.1.1: the first Ada version. It has 32 of the 38 public functions. The six arithmetic functions are not ported yet.

## Licence

MIT or Apache Licence 2.0, at your option.

## Technical notes

### Tests

From the repository root, run `tools/gate.sh` for the complete check. The Ada steps build the library with warnings as errors, check the format and the rules, prove the SPARK units and run the AUnit tests in `ada/tests/`. The tests replay the same exact tables as the Rust tests, and they check this page and `ada/alire.toml`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
