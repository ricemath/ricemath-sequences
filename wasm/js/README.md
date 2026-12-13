# @ricemath/sequences, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#vb)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type that you chose, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

Students, teachers, programmers and puzzle fans use it. Anyone who needs exact counting numbers can use it.

Example: `binomial(12, 5)` gives 792. This is the number of ways to pick 5 players from 12.

This package calculates exact integer sequences from JavaScript and TypeScript. Every number comes from the packaged `.wasm` file (a small program in the WebAssembly format). The JavaScript wrapper only passes values in and out. It calculates nothing.

## Install

```sh
npm install @ricemath/sequences
```

- Package: `@ricemath/sequences` on npm. Release 0.1.1 is the first one (2026-12-12).
- Node 22 or later, or a current browser that supports WebAssembly. The package has no dependencies.
- The package is an ES module only. It has TypeScript declarations (`sequences.d.ts`).
- Import line: `import { load, SequencesError, STATUS } from '@ricemath/sequences';`

## Quick start

Node: get a result. In Node, `load()` reads `sequences.wasm` from the package.

```js
import { load } from '@ricemath/sequences';

const m = await load();
console.log(m.f64.binomial(52n, 5n)); // 2598960
console.log(m.f64.fibonacci(90)); // 2880067194370816120
console.log(m.f64.isPrime(1000000007n)); // true
```

Node: show an error. A call with a value that has no answer throws a `SequencesError`.

```js
import { load, SequencesError } from '@ricemath/sequences';

const m = await load();
try {
  m.f64.totient(0n);
} catch (e) {
  if (!(e instanceof SequencesError)) throw e;
  console.log(e.code); // invalid_input
  console.log(e.status); // 257
  console.log(e.input); // n
  console.log(e.reason); // must be positive
}
```

Browser: call `load()` with no argument and it fetches `sequences.wasm` from the folder of `sequences.js`. If a bundler moves the `.wasm` file, get the bytes yourself and pass them to `load`. You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/sequences';

const bytes = await (await fetch('/assets/sequences.wasm')).arrayBuffer();
const m = await load(bytes); // or load(await WebAssembly.compileStreaming(fetch(url)))
console.log(m.f64.totient(36n)); // 12
```

## Functions

All functions are members of `m.f64`, where `m` is the value that `load()` returns. `m.f64.call(name, args)` calls a function by its name in the library (for example `'divisor_sigma'`). `load()` also returns `version`, `exports` (the raw module exports) and `functionNames`.

Each example below uses `m` from `await load()`. The text block after each example is the real printed result.

| Function | What it gives |
|---|---|
| [`fibonacci`](#fibonacci) | Tells you the n-th Fibonacci number. |
| [`lucas`](#lucas) | Tells you the n-th Lucas number. |
| [`fibonacciInto`](#fibonacciinto) | Fills a list with the first Fibonacci numbers. |
| [`fibonacciIndex`](#fibonacciindex) | Tells you if a number is a Fibonacci number, and which one. |
| [`binomial`](#binomial) | Tells you how many ways exist to pick k things from n things when the order does not matter. |
| [`catalan`](#catalan) | Tells you the n-th Catalan number. |
| [`bell`](#bell) | Tells you how many ways exist to split a set of n things into groups. |
| [`stirling2`](#stirling2) | Tells you how many ways exist to split n things into exactly k non-empty groups. |
| [`stirling1`](#stirling1) | Tells you how many ways exist to seat n people at k round tables. |
| [`factorial`](#factorial) | Tells you the product of all whole numbers from 1 up to n. |
| [`doubleFactorial`](#doublefactorial) | Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. |
| [`subfactorial`](#subfactorial) | Tells you how many ways exist to put n things in a new order so that none stays in its old place. |
| [`polygonal`](#polygonal) | Tells you the n-th number of a polygon family. |
| [`pyramidal`](#pyramidal) | Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. |
| [`polygonalIndex`](#polygonalindex) | Tells you if a number is a polygon number for a given number of sides, and which one. |
| [`partitionsInto`](#partitionsinto) | Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. |
| [`distinctPartitionsInto`](#distinctpartitionsinto) | Fills a list with the number of ways to write each whole number as a sum of different whole numbers. |
| [`isPrime`](#isprime) | Tells you if a number is prime. |
| [`nextPrime`](#nextprime) | Tells you the first prime above a number. |
| [`prevPrime`](#prevprime) | Tells you the last prime below a number. |
| [`primesInto`](#primesinto) | Fills a list with the first primes in order. |
| [`nthPrime`](#nthprime) | Tells you the n-th prime. |
| [`totient`](#totient) | Tells you how many numbers from 1 to n share no factor with n. |
| [`mobius`](#mobius) | Tells you 0 if a square divides n. |
| [`divisorCount`](#divisorcount) | Tells you how many numbers divide n with no remainder. |
| [`divisorSigma`](#divisorsigma) | Tells you the sum of the k-th powers of all divisors of n. |
| [`omega`](#omega) | Tells you how many different primes divide n. |
| [`bigOmega`](#bigomega) | Tells you how many prime factors n has when you count repeats. |
| [`binomialTransform`](#binomialtransform) | Turns one list of numbers into another with binomial weights. |
| [`inverseBinomialTransform`](#inversebinomialtransform) | Undoes the binomial transform. |
| [`mobiusTransform`](#mobiustransform) | Turns a list into a new list by a signed sum over the divisors of each place. |
| [`inverseMobiusTransform`](#inversemobiustransform) | Turns a list into a new list by adding the terms at the divisors of each place. |
| [`eulerTransform`](#eulertransform) | Turns a list of counts into the list of counts of the whole. |
| [`inverseEulerTransform`](#inverseeulertransform) | Undoes the Euler transform. |
| [`berlekampMassey`](#berlekampmassey) | Finds the shortest rule that makes a list of remainders. |
| [`guessLinearRecurrence`](#guesslinearrecurrence) | Guesses a rule with whole-number coefficients that makes a list of whole numbers. |
| [`linearRecurrenceNth`](#linearrecurrencenth) | Tells you the n-th term of a sequence that follows a rule on its earlier terms. |
| [`linearRecurrenceNthMod`](#linearrecurrencenthmod) | Tells you the remainder of the n-th term of a sequence that follows a rule. |

### `fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Call:** `m.f64.fibonacci(n: number)`, or `m.f64.call('fibonacci', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The index | a whole number from 0 up. Counting starts at 0, so F(0) is 0 and F(1) is 1. The result must fit 64 bits (up to n = 93). |

**Result:** The Fibonacci number F(n). Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.fibonacci(90));
```

```text
2880067194370816120
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Call:** `m.f64.lucas(n: number)`, or `m.f64.call('lucas', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The index | a whole number from 0 up. L(0) is 2 and L(1) is 1. The result must fit 64 bits. |

**Result:** The Lucas number L(n). Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.lucas(10));
```

```text
123
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `fibonacciInto`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Call:** `m.f64.fibonacciInto(out: number)`, or `m.f64.call('fibonacci_into', [...])`. It returns `readonly bigint[]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `number` | terms | The number of terms to return. | 0 to 94 |

**Result:** `out[i]` holds F(i) for each place i. Type: `readonly bigint[]`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.fibonacciInto(10).join(' '));
```

```text
0 1 1 2 3 5 8 13 21 34
```

**Method:** It adds the two previous terms along the buffer.

### `fibonacciIndex`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Call:** `m.f64.fibonacciIndex(x: bigint)`, or `m.f64.call('fibonacci_index', [...])`. It returns `number | null`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `bigint` | none | Any a 128-bit unsigned number value | 0 or more. |

**Result:** `Some(n)` when x is the Fibonacci number F(n), and `None` otherwise. Type: `number | null`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| none | This function gives no library error for a valid call. | Nothing. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.fibonacciIndex(144n));
```

```text
12
```

**Method:** It walks up the Fibonacci numbers until it reaches or passes x.

### `binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Call:** `m.f64.binomial(n: bigint, k: bigint)`, or `m.f64.call('binomial', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | The number of things | 0 to 18446744073709551615. |
| `k` | `bigint` | none | The number to pick | 0 to 18446744073709551615. When k is more than n, the answer is 0. |

**Result:** The binomial coefficient C(n, k). Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.binomial(52n, 5n));
```

```text
2598960
```

**Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

### `catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Call:** `m.f64.catalan(n: number)`, or `m.f64.call('catalan', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | a whole number from 0 up. Values above 1000 always overflow. | none beyond the type. |

**Result:** The Catalan number C(n). Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.catalan(10));
```

```text
16796
```

**Method:** It builds each term from the term before it with an exact division.

### `bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Call:** `m.f64.bell(n: number)`, or `m.f64.call('bell', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The size of the set | a whole number. Values of 64 or more always overflow. |

**Result:** The Bell number B(n). Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.bell(10));
```

```text
115975
```

**Method:** It builds a triangle of sums, row by row, and reads the last entry.

### `stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Call:** `m.f64.stirling2(n: number, k: number)`, or `m.f64.call('stirling2', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The number of things | 0 to 65535. |
| `k` | `number` | none | The number of groups | a whole number. When k is more than n, the answer is 0. |

**Result:** The Stirling number of the second kind S(n, k). Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `n` is more than 65535. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.stirling2(10, 3));
```

```text
9330
```

**Method:** It updates a narrow band of values with an exact sum for each group.

### `stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Call:** `m.f64.stirling1(n: number, k: number)`, or `m.f64.call('stirling1', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The number of things | 0 to 65535. |
| `k` | `number` | none | The number of cycles | a whole number. When k is more than n, the answer is 0. |

**Result:** The unsigned Stirling number of the first kind c(n, k). Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `n` is more than 65535. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.stirling1(10, 3));
```

```text
1172700
```

**Method:** It updates a narrow band of values with an exact sum for each cycle.

### `factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Call:** `m.f64.factorial(n: number)`, or `m.f64.call('factorial', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | a whole number from 0 up. 0! is 1. The last fit is 20!. | none beyond the type. |

**Result:** n! Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.factorial(10));
```

```text
3628800
```

**Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

### `doubleFactorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Call:** `m.f64.doubleFactorial(n: number)`, or `m.f64.call('double_factorial', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | a whole number from 0 up. 0!! is 1. | none beyond the type. |

**Result:** n!! Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.doubleFactorial(9));
```

```text
945
```

**Method:** It multiplies every second number with checked arithmetic.

### `subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Call:** `m.f64.subfactorial(n: number)`, or `m.f64.call('subfactorial', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | a whole number from 0 to 4294967295. | none beyond the type. |

**Result:** The subfactorial !n. Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.subfactorial(10));
```

```text
1334961
```

**Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

### `polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Call:** `m.f64.polygonal(s: number, n: bigint)`, or `m.f64.call('polygonal', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | none | The number of sides | 3 to 4294967295. |
| `n` | `bigint` | none | The index | 0 to 18446744073709551615. |

**Result:** The n-th s-gonal number. Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `s` is less than 3. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.polygonal(5, 10n));
```

```text
145
```

**Method:** It uses the closed formula for the sum of an arithmetic series.

### `pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Call:** `m.f64.pyramidal(s: number, n: bigint)`, or `m.f64.call('pyramidal', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | none | The number of sides | 3 to 4294967295. |
| `n` | `bigint` | none | The number of layers | 0 to 18446744073709551615. Zero layers give 0. |

**Result:** The s-gonal pyramidal number. Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `s` is less than 3. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.pyramidal(3, 10n));
```

```text
220
```

**Method:** It sums the polygon layers with an exact formula.

### `polygonalIndex`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Call:** `m.f64.polygonalIndex(s: number, x: bigint)`, or `m.f64.call('polygonal_index', [...])`. It returns `bigint | null`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | none | The number of sides | 3 to 4294967295. |
| `x` | `bigint` | none | The number to test | 0 to 18446744073709551615. |

**Result:** `Some(n)` when x is the n-th s-gonal number, and `None` otherwise. Type: `bigint | null`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `s` is less than 3. | Give a value inside the limits of the Inputs table. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.polygonalIndex(3, 55n));
```

```text
10
```

**Method:** It solves the polygon formula for n and checks the answer.

### `partitionsInto`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Call:** `m.f64.partitionsInto(out: number)`, or `m.f64.call('partitions_into', [...])`. It returns `readonly bigint[]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `number` | terms | The number of terms to return. | 0 to 417 |

**Result:** `out[n]` holds p(n), the number of partitions of n. Type: `readonly bigint[]`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.partitionsInto(10).join(' '));
```

```text
1 1 2 3 5 7 11 15 22 30
```

**Method:** It adds each part size in turn, with exact sums.

### `distinctPartitionsInto`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Call:** `m.f64.distinctPartitionsInto(out: number)`, or `m.f64.call('distinct_partitions_into', [...])`. It returns `readonly bigint[]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `number` | terms | The number of terms to return. | 0 to 792 |

**Result:** `out[n]` holds q(n), the number of partitions of n into different parts. Type: `readonly bigint[]`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.distinctPartitionsInto(10).join(' '));
```

```text
1 1 1 2 2 3 4 5 6 8
```

**Method:** It adds each part size in turn, in reverse order, with exact sums.

### `isPrime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Call:** `m.f64.isPrime(n: bigint)`, or `m.f64.call('is_prime', [...])`. It returns `boolean`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | any a 64-bit unsigned number value. Numbers below 2 are not prime. | none beyond the type. |

**Result:** `true` or `false`. The answer is exact for every a 64-bit unsigned number. Type: `boolean`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| none | This function gives no library error for a valid call. | Nothing. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.isPrime(1000000007n));
```

```text
true
```

**Method:** It uses a fixed test that is correct for every a 64-bit unsigned number.

### `nextPrime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Call:** `m.f64.nextPrime(n: bigint)`, or `m.f64.call('next_prime', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | Any a 64-bit unsigned number value. the answer is above n | also when n is prime. |

**Result:** The smallest prime above n. Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `overflow` | No larger prime fits `u64`. The largest `u64` prime is 18446744073709551557 | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.nextPrime(100n));
```

```text
101
```

**Method:** It tests n+1, n+2 and so on until it finds a prime.

### `prevPrime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Call:** `m.f64.prevPrime(n: bigint)`, or `m.f64.call('prev_prime', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | a a 64-bit unsigned number value of at least 3. | none beyond the type. |

**Result:** The largest prime below n. Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `no_value` | `n` is 2 or less, because no prime exists below 2. | Give an input that has an answer. See the limits in Inputs. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.prevPrime(100n));
```

```text
97
```

**Method:** It tests n-1, n-2 and so on down until it finds a prime.

### `primesInto`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Call:** `m.f64.primesInto(out: number)`, or `m.f64.call('primes_into', [...])`. It returns `readonly bigint[]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `number` | terms | The number of terms to return. | 0 or more |

**Result:** `out[i]` holds the (i+1)-th prime, so `out[0]` is 2. Type: `readonly bigint[]`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| none | This function gives no library error for a valid call. | Nothing. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.primesInto(10).join(' '));
```

```text
2 3 5 7 11 13 17 19 23 29
```

**Method:** It walks the primes in order with a prime test.

### `nthPrime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Call:** `m.f64.nthPrime(n: number)`, or `m.f64.call('nth_prime', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | The place | 1 to 4294967295. |

**Result:** The n-th prime. Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.nthPrime(1000));
```

```text
7919
```

**Method:** It walks the primes in order and counts them.

### `totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Call:** `m.f64.totient(n: bigint)`, or `m.f64.call('totient', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | The input number. | 1 to 18446744073709551615. totient(1) is 1. |

**Result:** Euler's totient of n. Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.totient(36n));
```

```text
12
```

**Method:** It splits n into prime factors and applies the product formula.

### `mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Call:** `m.f64.mobius(n: bigint)`, or `m.f64.call('mobius', [...])`. It returns `number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | The input number. | 1 to 18446744073709551615. |

**Result:** The Moebius value: -1, 0 or 1. Type: `number`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.mobius(30n));
```

```text
-1
```

**Method:** It splits n into prime factors and looks at their powers.

### `divisorCount`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Call:** `m.f64.divisorCount(n: bigint)`, or `m.f64.call('divisor_count', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | The input number. | 1 to 18446744073709551615. |

**Result:** The number of divisors of n. Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.divisorCount(36n));
```

```text
9
```

**Method:** It splits n into prime factors and multiplies the powers plus 1.

### `divisorSigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Call:** `m.f64.divisorSigma(k: number, n: bigint)`, or `m.f64.call('divisor_sigma', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `number` | none | The power | 0 to 4294967295. |
| `n` | `bigint` | none | The input number. | 1 to 18446744073709551615. |

**Result:** The sum of d to the power k, over all divisors d of n. Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 64 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.divisorSigma(1, 12n));
```

```text
28
```

**Method:** It splits n into prime factors and multiplies the sum for each prime.

### `omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Call:** `m.f64.omega(n: bigint)`, or `m.f64.call('omega', [...])`. It returns `number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | The input number. | 1 to 18446744073709551615. |

**Result:** The number of different prime factors. Type: `number`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.omega(360n));
```

```text
3
```

**Method:** It splits n into prime factors and counts them once each.

### `bigOmega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Call:** `m.f64.bigOmega(n: bigint)`, or `m.f64.call('big_omega', [...])`. It returns `number`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | none | The input number. | 1 to 18446744073709551615. |

**Result:** The number of prime factors with repeats. Type: `number`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `n` is 0. | Give a value inside the limits of the Inputs table. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.bigOmega(360n));
```

```text
6
```

**Method:** It splits n into prime factors and adds the powers.

### `binomialTransform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Call:** `m.f64.binomialTransform(a: readonly bigint[], out: number)`, or `m.f64.call('binomial_transform', [...])`. It returns `readonly bigint[]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `readonly bigint[]` | elements | The input terms | at most 128 whole numbers (a 128-bit signed number). |
| `out` | `number` | elements (a length, not a buffer) | a length that is at least as long as `a`. | none beyond the type. |

**Result:** `out` holds the transformed terms. Type: `readonly bigint[]`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `a` has more than 128 terms, `out` is shorter than `a`. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 128 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.binomialTransform([1n, 2n, 3n, 4n, 5n, 6n], 6).join(' '));
```

```text
1 3 8 20 48 112
```

**Method:** It sums each term with its binomial weight, with checked arithmetic.

### `inverseBinomialTransform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Call:** `m.f64.inverseBinomialTransform(a: readonly bigint[], out: number)`, or `m.f64.call('inverse_binomial_transform', [...])`. It returns `readonly bigint[]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `readonly bigint[]` | elements | The input terms | at most 128 whole numbers (a 128-bit signed number). |
| `out` | `number` | elements (a length, not a buffer) | a length that is at least as long as `a`. | none beyond the type. |

**Result:** `out` holds the original terms. Type: `readonly bigint[]`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `a` has more than 128 terms, `out` is shorter than `a`. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 128 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.inverseBinomialTransform([1n, 2n, 3n, 4n, 5n, 6n], 6).join(' '));
```

```text
1 1 0 0 0 0
```

**Method:** It sums each term with its binomial weight and an alternating sign.

### `mobiusTransform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Call:** `m.f64.mobiusTransform(a: readonly bigint[], out: number)`, or `m.f64.call('mobius_transform', [...])`. It returns `readonly bigint[]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `readonly bigint[]` | elements | The input terms | indexed from 1 (`a[0]` is the first term). |
| `out` | `number` | elements (a length, not a buffer) | a length that is at least as long as `a`. | none beyond the type. |

**Result:** `out` holds the transformed terms. Type: `readonly bigint[]`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `out` is shorter than `a`. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 128 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.mobiusTransform([1n, 2n, 3n, 4n, 5n, 6n], 6).join(' '));
```

```text
1 1 2 2 4 2
```

**Method:** It sums each term with the Moebius value of the quotient.

### `inverseMobiusTransform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Call:** `m.f64.inverseMobiusTransform(a: readonly bigint[], out: number)`, or `m.f64.call('inverse_mobius_transform', [...])`. It returns `readonly bigint[]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `readonly bigint[]` | elements | The input terms | indexed from 1. |
| `out` | `number` | elements (a length, not a buffer) | a length that is at least as long as `a`. | none beyond the type. |

**Result:** `out` holds the summed terms. Type: `readonly bigint[]`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `out` is shorter than `a`. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 128 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.inverseMobiusTransform([1n, 2n, 3n, 4n, 5n, 6n], 6).join(' '));
```

```text
1 3 4 7 6 12
```

**Method:** It adds the terms at every divisor of each place.

### `eulerTransform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Call:** `m.f64.eulerTransform(a: readonly bigint[], out: number, work: number)`, or `m.f64.call('euler_transform', [...])`. It returns `readonly bigint[]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `readonly bigint[]` | elements | The input terms | indexed from 1 (`a[0]` is the first term). |
| `out` | `number` | elements (a length, not a buffer) | a length at least as long as `a`. | none beyond the type. |
| `work` | `number` | elements (a length, not a buffer) | a scratch length at least as long as `a`. | none beyond the type. |

**Result:** `out[0]` holds the first output term (index 1). Type: `readonly bigint[]`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `out` or `work` is shorter than `a`. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 128 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.eulerTransform([1n, 2n, 3n, 4n, 5n, 6n], 6, 6).join(' '));
```

```text
1 3 6 13 24 48
```

**Method:** It builds the output with a sum over divisors and an exact division.

### `inverseEulerTransform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Call:** `m.f64.inverseEulerTransform(b: readonly bigint[], out: number, work: number)`, or `m.f64.call('inverse_euler_transform', [...])`. It returns `readonly bigint[]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `readonly bigint[]` | elements | The input terms | indexed from 1. |
| `out` | `number` | elements (a length, not a buffer) | a length at least as long as `b`. | none beyond the type. |
| `work` | `number` | elements (a length, not a buffer) | a scratch length at least as long as `b`. | none beyond the type. |

**Result:** `out[0]` holds the first recovered term (index 1). Type: `readonly bigint[]`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `out` or `work` is shorter than `b`. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 128 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.inverseEulerTransform([1n, 2n, 3n, 4n, 5n, 6n], 6, 6).join(' '));
```

```text
1 1 1 0 0 -1
```

**Method:** It solves for each term in turn with exact arithmetic.

### `berlekampMassey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Call:** `m.f64.berlekampMassey(seq: readonly bigint[], p: bigint, out: number, work: number)`, or `m.f64.call('berlekamp_massey', [...])`. It returns `readonly bigint[]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `readonly bigint[]` | elements | The terms | each from 0 up to below `p`. |
| `p` | `bigint` | none | a prime from 2 to 18446744073709551615. | none beyond the type. |
| `out` | `number` | elements (a length, not a buffer) | a length with at least as many places as `seq`. | none beyond the type. |
| `work` | `number` | elements (a length, not a buffer) | A scratch length of at least 2 times the length of `seq` | plus 2. |

**Result:** The length L of the rule. The first L places of `out` hold its coefficients. Type: `readonly bigint[]`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `p` is not prime, a term is `p` or more. A buffer is too short. | Give a value inside the limits of the Inputs table. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.berlekampMassey([1n, 1n, 2n, 3n, 5n, 8n, 13n, 21n], 101n, 8, 18).join(' '));
```

```text
1 1
```

**Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

### `guessLinearRecurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Call:** `m.f64.guessLinearRecurrence(seq: readonly bigint[], out: number, work: number)`, or `m.f64.call('guess_linear_recurrence', [...])`. It returns `readonly bigint[] | null`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `readonly bigint[]` | elements | the terms (a 128-bit signed number). | none beyond the type. |
| `out` | `number` | elements (a length, not a buffer) | a length with at least as many places as `seq`. | none beyond the type. |
| `work` | `number` | elements (a length, not a buffer) | A scratch length of at least 5 times the length of `seq` | plus 2. |

**Result:** `Some(L)` when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of `out` hold the coefficients. It gives `None` when no such rule exists. Type: `readonly bigint[] | null`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `out` or `work` is too short. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 128 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.guessLinearRecurrence([0n, 1n, 1n, 2n, 3n, 5n, 8n, 13n, 21n, 34n], 10, 52).join(' '));
```

```text
1 1
```

**Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

### `linearRecurrenceNth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Call:** `m.f64.linearRecurrenceNth(coeffs: readonly bigint[], init: readonly bigint[], n: bigint, work: number)`, or `m.f64.call('linear_recurrence_nth', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `readonly bigint[]` | elements | The coefficients | at least 1, with the one for the previous term first. |
| `init` | `readonly bigint[]` | elements | The first terms | as many as `coeffs`. |
| `n` | `bigint` | none | The index | from 0. |
| `work` | `number` | elements (a length, not a buffer) | A scratch length at least as long as `coeffs`. it takes n steps | so a very large n is slow. |

**Result:** The exact term a(n) as an a 128-bit signed number. Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `coeffs` is empty, `init` has another length, `work` is too short. | Give a value inside the limits of the Inputs table. |
| `overflow` | The exact result does not fit 128 bits. | Use a smaller input. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.linearRecurrenceNth([1n, 1n], [0n, 1n], 50n, 2));
```

```text
12586269025
```

**Method:** It runs the rule n times with checked arithmetic.

### `linearRecurrenceNthMod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Call:** `m.f64.linearRecurrenceNthMod(coeffs: readonly bigint[], init: readonly bigint[], n: bigint, p: bigint, work: number)`, or `m.f64.call('linear_recurrence_nth_mod', [...])`. It returns `bigint`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `readonly bigint[]` | elements | The coefficients | each below `p`. |
| `init` | `readonly bigint[]` | elements | The first terms | each below `p`, as many as `coeffs`. |
| `n` | `bigint` | none | The index | from 0. |
| `p` | `bigint` | none | The modulus | 2 or more. |
| `work` | `number` | elements (a length, not a buffer) | a scratch length of at least 4 times the length of `coeffs`. | none beyond the type. |

**Result:** The term a(n) modulo `p`. Type: `bigint`. Unit: none.

**Errors:**

| Code | Cause | What to correct |
|---|---|---|
| `invalid_input` | `p` is less than 2, `coeffs` is empty or has a value of `p` or more, `init` has another length or a value of `p` or more. `work` is too short. | Give a value inside the limits of the Inputs table. |
| `bad_call` | An argument has the wrong type or is out of range for its type. | Pass a `bigint` or a `number` as the Inputs table shows. |

**Example:**

```js
console.log(m.f64.linearRecurrenceNthMod([1n, 1n], [0n, 1n], 1000n, 1000000007n, 8));
```

```text
517691607
```

**Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

## Errors

Every library error is a `SequencesError`. It extends `Error` and has these fields:

- `status`: a number. It is the error kind, plus 256 times the one-based place of the wrong argument when one is known. The numbers of the kinds are in the exported `STATUS` object.
- `code`: the name of the error kind, as the table shows.
- `input`: the name of the argument that has the fault (a string, empty when none).
- `reason`: a short text that tells what is wrong.
- `detail`: a frozen object with more context, or `null` (`ErrorDetail` in the declarations).

| `code` | `STATUS` name | When it is thrown |
|---|---|---|
| `invalid_input` | `INVALID_INPUT` (1) | An argument is outside the limits of the function. Correct the argument. |
| `overflow` | `OVERFLOW` (2) | The exact result does not fit the result type. The package never gives a rounded value. Use a smaller input. |
| `no_value` | `NO_VALUE` (3) | The function has no answer for this input, for example the prime below 2. |
| `null_pointer` | `NULL_POINTER` (4) | An internal pointer was null. This does not happen in a normal call. |
| `panic` | `PANIC` (5) | An internal fault was caught. Report it as an issue. |
| `unknown_error` | `UNKNOWN_ERROR` (6) | An error kind that this package does not know. |
| `bad_call` | `BAD_CALL` (100) | The call is wrong before the module runs: an unknown function name, a wrong argument type, a value out of range for its type, or a wrong count of arguments. `detail` is `null`. |

## Number types

- `bigint`: every argument and result of 64 bits or more, and every element of a list. Write a literal with `n`, for example `36n`.
- `number`: small counts and indexes that fit 32 bits (for example `n` of `fibonacci`), the lengths `out` and `work`, the sign of `mobius`, and the counts of `omega` and `bigOmega`. A `number` argument must be a whole number from 0 up.
- `boolean`: the result of `isPrime`.
- `readonly bigint[]`: a list. A list argument is an array of `bigint`. A list result is a frozen array.
- `null`: the result when a value is absent (`polygonalIndex`, `fibonacciIndex`, `guessLinearRecurrence`). Absence is a result, not an error.
- The arguments `out` and `work` are lengths, not buffers. The package makes the buffers itself.
- Every result is exact. A result that does not fit is an `overflow` error.

## Accuracy

Every successful result is exact. The package never rounds. The results of all 38 functions were compared with exact integer values that a separate program computed from the definitions. The comparison uses integer equality, not an error tolerance. The largest error is 0. The comparison is not a speed test, and it is not a proof for all inputs.

## Release notes

- Unreleased: this page has a plain-language section for each function, with inputs, results, errors and a checked example.
- 0.1.1 (2026-12-12): first release on npm as `@ricemath/sequences`. It has a WebAssembly module with a JavaScript wrapper and types for all 38 sequence functions, and a checked Node example.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Help

To report a problem or ask a question, open an issue: https://github.com/ricemath/ricemath-sequences/issues

## Technical notes

- The folder `wasm/js/` of the repository is the npm package. `wasm/build-npm.sh` builds the module and copies it to `wasm/js/sequences.wasm` with the licence files.
- The wrapper `sequences.js` has no import and no wasm-bindgen. Each `load()` creates an independent instance. Every call after loading is synchronous. Memory views are refreshed after a call that can grow memory, and results are copied before another call can overwrite them.
- The name `f64` describes the storage of the argument slots of the module, not a floating-point type. Wide values are copied as bits.
- The full guide for maintainers, with the module ABI, is at https://github.com/ricemath/ricemath-sequences/blob/main/docs/wasm.md
- The tests are `wasm/tests/*.mjs`. `readme.mjs` runs the examples of this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
