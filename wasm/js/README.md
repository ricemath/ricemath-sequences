# @ricemath/sequences, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sequences/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sequences/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sequences/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sequences/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sequences/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-sequences/blob/main/cobol/README.md)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type that you chose, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

Students, teachers, programmers and puzzle fans use it. Anyone who needs exact counting numbers can use it.


## Install

```sh
npm install @ricemath/sequences
```

Use Node 22 or later. The package is an ES module only.
It has no runtime dependencies.
Browsers must support WebAssembly, ES modules and `bigint` (exact large whole numbers).
Use a bundler or an import map to resolve the package name in a browser.
The package includes TypeScript declarations.
Set the TypeScript target to ES2020 or later for `bigint` literals.
Include the DOM library types for `WebAssembly`.
Use the same import in both languages:
`import { load, SequencesError } from '@ricemath/sequences';`.

## Quick start

Run this complete Node program as an `.mjs` file:

```js
import { load, SequencesError } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.fibonacci(90).toString());
console.log(m.f64.binomial(10n, 3n).toString());
```

```text
2880067194370816120
120
```

This second Node program handles an answer that is too large:

```js
import { load, SequencesError } from '@ricemath/sequences';
const m = await load();
try {
  m.f64.factorial(100);
} catch (e) {
  if (!(e instanceof SequencesError)) throw e;
  console.log(e.code);
}
```

```text
overflow
```

In a browser, put this code in a module script after you set up the import map.
Copy the packaged `sequences.wasm` to `/assets/sequences.wasm` on your web server.
You can also call `load()` without an argument when the module stays beside `sequences.js`.
A bundler can move the file. In that case, pass its bytes as shown here:

```js
import { load } from '@ricemath/sequences';
const bytes = await (await fetch('/assets/sequences.wasm')).arrayBuffer();
const m = await load(bytes);
console.log(m.f64.totient(36n).toString());
```

```text
12
```

## Functions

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


All 51 sequence functions are members of `m.f64`.
The `f64` name does not mean floating-point results.
`out` and `work` are element counts. The wrapper creates the buffers.

[`fibonacci`](#fibonacci) | [`lucas`](#lucas) | [`fibonacciInto`](#fibonacciinto) | [`fibonacciIndex`](#fibonacciindex) | [`binomial`](#binomial) | [`catalan`](#catalan) | [`bell`](#bell) | [`stirling2`](#stirling2) | [`stirling1`](#stirling1) | [`factorial`](#factorial) | [`doubleFactorial`](#doublefactorial) | [`subfactorial`](#subfactorial) | [`polygonal`](#polygonal) | [`pyramidal`](#pyramidal) | [`polygonalIndex`](#polygonalindex) | [`partitionsInto`](#partitionsinto) | [`distinctPartitionsInto`](#distinctpartitionsinto) | [`isPrime`](#isprime) | [`nextPrime`](#nextprime) | [`prevPrime`](#prevprime) | [`primesInto`](#primesinto) | [`nthPrime`](#nthprime) | [`totient`](#totient) | [`mobius`](#mobius) | [`divisorCount`](#divisorcount) | [`divisorSigma`](#divisorsigma) | [`omega`](#omega) | [`bigOmega`](#bigomega) | [`binomialTransform`](#binomialtransform) | [`inverseBinomialTransform`](#inversebinomialtransform) | [`mobiusTransform`](#mobiustransform) | [`inverseMobiusTransform`](#inversemobiustransform) | [`eulerTransform`](#eulertransform) | [`inverseEulerTransform`](#inverseeulertransform) | [`berlekampMassey`](#berlekampmassey) | [`guessLinearRecurrence`](#guesslinearrecurrence) | [`linearRecurrenceNth`](#linearrecurrencenth) | [`linearRecurrenceNthMod`](#linearrecurrencenthmod) | [`motzkin`](#motzkin) | [`motzkinU128`](#motzkinu128) | [`schroederLarge`](#schroederlarge) | [`schroederLargeU128`](#schroederlargeu128) | [`schroederSmall`](#schroedersmall) | [`schroederSmallU128`](#schroedersmallu128) | [`zigzag`](#zigzag) | [`zigzagU128`](#zigzagu128) | [`zigzagWorkLen`](#zigzagworklen) | [`bernoulli`](#bernoulli) | [`genocchi`](#genocchi) | [`primeCountWorkLen`](#primecountworklen) | [`primeCount`](#primecount)

### `fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Call:** `m.f64.fibonacci(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Zero-based term index | 0 to 93; larger results overflow |

**Result:** `bigint`; unit: dimensionless integers. The Fibonacci number F(n).

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.fibonacci(10));
```

```text
55n
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Call:** `m.f64.lucas(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1 |

The first terms are L(0) = 2 and L(1) = 1.

**Result:** `bigint`; unit: dimensionless integers. The Lucas number L(n).

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.lucas(10));
```

```text
123n
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `fibonacciInto`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Call:** `m.f64.fibonacciInto(out: number): readonly bigint[]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `number` | elements | Output capacity | 0 to 94 terms |

**Result:** `readonly bigint[]`; unit: dimensionless integers. The returned array contains the output terms. `result[i]` holds F(i) for each place i.

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.fibonacciInto(8).join(", "));
```

```text
0, 1, 1, 2, 3, 5, 8, 13
```

**Method:** It adds the two previous terms along the buffer.

### `fibonacciIndex`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Call:** `m.f64.fibonacciIndex(x: bigint): number | null`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `bigint` | dimensionless integer | Number to test | 0 to 2^128 - 1 |

**Result:** `number | null`; unit: dimensionless integers. an index when x is the Fibonacci number F(n), and `null` otherwise.

When a value appears twice, the result is the first index.

**Errors:**

- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.fibonacciIndex(55n));
```

```text
10
```

**Method:** It walks up the Fibonacci numbers until it reaches or passes x.

### `binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Call:** `m.f64.binomial(n: bigint, k: bigint): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | dimensionless integer | Number of things | 0 to 2^64 - 1 |
| `k` | `bigint` | dimensionless integer | Number to select | 0 to 2^64 - 1; k > n gives 0 |

**Result:** `bigint`; unit: dimensionless integers. The binomial coefficient C(n, k).

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.binomial(12n, 5n));
```

```text
792n
```

**Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

### `catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Call:** `m.f64.catalan(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Zero-based term index | 0 to 2^32 - 1; values above 1000 always overflow |

**Result:** `bigint`; unit: dimensionless integers. The Catalan number C(n).

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.catalan(5));
```

```text
42n
```

**Method:** It builds each term from the term before it with an exact division.

### `bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Call:** `m.f64.bell(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Number of things | 0 to 2^32 - 1; values of 64 or more always overflow |

**Result:** `bigint`; unit: dimensionless integers. The Bell number B(n).

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.bell(5));
```

```text
52n
```

**Method:** It builds a triangle of sums, row by row, and reads the last entry.

### `stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Call:** `m.f64.stirling2(n: number, k: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Number of things | 0 to 65535 |
| `k` | `number` | dimensionless integer | Number of groups | 0 to 2^32 - 1; k > n gives 0 |

**Result:** `bigint`; unit: dimensionless integers. The Stirling number of the second kind S(n, k).

**Errors:**

- `invalid_input`: n exceeds 65535. Use n <= 65535.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.stirling2(5, 3));
```

```text
25n
```

**Method:** It updates a narrow band of values with an exact sum for each group.

### `stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Call:** `m.f64.stirling1(n: number, k: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Number of things | 0 to 65535 |
| `k` | `number` | dimensionless integer | Number of cycles | 0 to 2^32 - 1; k > n gives 0 |

**Result:** `bigint`; unit: dimensionless integers. The unsigned Stirling number of the first kind c(n, k).

**Errors:**

- `invalid_input`: n exceeds 65535. Use n <= 65535.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.stirling1(5, 3));
```

```text
35n
```

**Method:** It updates a narrow band of values with an exact sum for each cycle.

### `factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Call:** `m.f64.factorial(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Number of things | 0 to 20; larger results overflow |

For n = 0, the result is 1.

**Result:** `bigint`; unit: dimensionless integers. n!

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.factorial(6));
```

```text
720n
```

**Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

### `doubleFactorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Call:** `m.f64.doubleFactorial(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Number of things | 0 to 2^32 - 1 |

For n = 0, the result is 1.

**Result:** `bigint`; unit: dimensionless integers. n!!

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.doubleFactorial(7));
```

```text
105n
```

**Method:** It multiplies every second number with checked arithmetic.

### `subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Call:** `m.f64.subfactorial(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Number of things | 0 to 2^32 - 1 |

**Result:** `bigint`; unit: dimensionless integers. The subfactorial !n.

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.subfactorial(5));
```

```text
44n
```

**Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

### `polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Call:** `m.f64.polygonal(s: number, n: bigint): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | dimensionless integer | Number of polygon sides | 3 to 2^32 - 1 |
| `n` | `bigint` | dimensionless integer | Zero-based term index | 0 to 2^64 - 1 |

**Result:** `bigint`; unit: dimensionless integers. The n-th s-gonal number.

**Errors:**

- `invalid_input`: s is less than 3. Use at least 3 sides.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.polygonal(4, 5n));
```

```text
25n
```

**Method:** It uses the closed formula for the sum of an arithmetic series.

### `pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Call:** `m.f64.pyramidal(s: number, n: bigint): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | dimensionless integer | Number of polygon sides | 3 to 2^32 - 1 |
| `n` | `bigint` | dimensionless integer | Number of layers | 0 to 2^64 - 1 |

**Result:** `bigint`; unit: dimensionless integers. The s-gonal pyramidal number.

**Errors:**

- `invalid_input`: s is less than 3. Use at least 3 sides.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.pyramidal(4, 3n));
```

```text
14n
```

**Method:** It sums the polygon layers with an exact formula.

### `polygonalIndex`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Call:** `m.f64.polygonalIndex(s: number, x: bigint): bigint | null`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | dimensionless integer | Number of polygon sides | 3 to 2^32 - 1 |
| `x` | `bigint` | dimensionless integer | Number to test | 0 to 2^64 - 1 |

**Result:** `bigint | null`; unit: dimensionless integers. an index when x is the n-th s-gonal number, and `null` otherwise.

**Errors:**

- `invalid_input`: s is less than 3. Use at least 3 sides.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.polygonalIndex(4, 25n));
```

```text
5n
```

**Method:** It solves the polygon formula for n and checks the answer.

### `partitionsInto`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Call:** `m.f64.partitionsInto(out: number): readonly bigint[]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `number` | elements | Output capacity | 0 to 417 terms |

**Result:** `readonly bigint[]`; unit: dimensionless integers. The returned array contains the output terms. `result[n]` holds p(n), the number of partitions of n.

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.partitionsInto(8).join(", "));
```

```text
1, 1, 2, 3, 5, 7, 11, 15
```

**Method:** It adds each part size in turn, with exact sums.

### `distinctPartitionsInto`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Call:** `m.f64.distinctPartitionsInto(out: number): readonly bigint[]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `number` | elements | Output capacity | 0 to 792 terms |

**Result:** `readonly bigint[]`; unit: dimensionless integers. The returned array contains the output terms. `result[n]` holds q(n), the number of partitions of n into different parts.

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.distinctPartitionsInto(8).join(", "));
```

```text
1, 1, 1, 2, 2, 3, 4, 5
```

**Method:** It adds each part size in turn, in reverse order, with exact sums.

### `isPrime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Call:** `m.f64.isPrime(n: bigint): boolean`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | dimensionless integer | Number to test | 0 to 2^64 - 1 |

**Result:** `boolean`; unit: dimensionless integers. `true` or `false`. The answer is exact for every unsigned 64-bit input.

**Errors:**

- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.isPrime(97n));
```

```text
true
```

**Method:** It uses a fixed test that is correct for every unsigned 64-bit input.

### `nextPrime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Call:** `m.f64.nextPrime(n: bigint): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | dimensionless integer | Number to test | 0 to 2^64 - 1; no larger prime fits above or at 18446744073709551557 |

**Result:** `bigint`; unit: dimensionless integers. The smallest prime above n.

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.nextPrime(100n));
```

```text
101n
```

**Method:** It tests n+1, n+2 and so on until it finds a prime.

### `prevPrime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Call:** `m.f64.prevPrime(n: bigint): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | dimensionless integer | Number to test | 3 to 2^64 - 1; smaller inputs give no_value |

**Result:** `bigint`; unit: dimensionless integers. The largest prime below n.

**Errors:**

- `no_value`: n is at most 2. Use n >= 3.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.prevPrime(100n));
```

```text
97n
```

**Method:** It tests n-1, n-2 and so on down until it finds a prime.

### `primesInto`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Call:** `m.f64.primesInto(out: number): readonly bigint[]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `number` | elements | Output capacity | 0 to 2^32 - 1 |

**Result:** `readonly bigint[]`; unit: dimensionless integers. The returned array contains the output terms. `result[i]` holds the (i+1)-th prime, so `result[0]` is 2.

**Errors:**

- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.primesInto(8).join(", "));
```

```text
2, 3, 5, 7, 11, 13, 17, 19
```

**Method:** It walks the primes in order with a prime test.

### `nthPrime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Call:** `m.f64.nthPrime(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | One-based prime index | 1 to 2^32 - 1 |

**Result:** `bigint`; unit: dimensionless integers. The n-th prime.

**Errors:**

- `invalid_input`: n is 0. Use n >= 1.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.nthPrime(10));
```

```text
29n
```

**Method:** It walks the primes in order and counts them.

### `totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Call:** `m.f64.totient(n: bigint): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | dimensionless integer | Number to test | 1 to 2^64 - 1 |

**Result:** `bigint`; unit: dimensionless integers. Euler's totient of n.

**Errors:**

- `invalid_input`: n is 0. Use n >= 1.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.totient(36n));
```

```text
12n
```

**Method:** It splits n into prime factors and applies the product formula.

### `mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Call:** `m.f64.mobius(n: bigint): number`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | dimensionless integer | Number to test | 1 to 2^64 - 1 |

**Result:** `number`; unit: dimensionless integers. The Moebius value: -1, 0 or 1.

**Errors:**

- `invalid_input`: n is 0. Use n >= 1.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.mobius(30n));
```

```text
-1
```

**Method:** It splits n into prime factors and looks at their powers.

### `divisorCount`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Call:** `m.f64.divisorCount(n: bigint): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | dimensionless integer | Number to test | 1 to 2^64 - 1 |

**Result:** `bigint`; unit: dimensionless integers. The number of divisors of n.

**Errors:**

- `invalid_input`: n is 0. Use n >= 1.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.divisorCount(36n));
```

```text
9n
```

**Method:** It splits n into prime factors and multiplies the powers plus 1.

### `divisorSigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Call:** `m.f64.divisorSigma(k: number, n: bigint): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `number` | dimensionless integer | Power of each divisor | 0 to 2^32 - 1 |
| `n` | `bigint` | dimensionless integer | Number to test | 1 to 2^64 - 1 |

**Result:** `bigint`; unit: dimensionless integers. The sum of d to the power k, over all divisors d of n.

**Errors:**

- `invalid_input`: n is 0. Use n >= 1.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.divisorSigma(1, 36n));
```

```text
91n
```

**Method:** It splits n into prime factors and multiplies the sum for each prime.

### `omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Call:** `m.f64.omega(n: bigint): number`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | dimensionless integer | Number to test | 1 to 2^64 - 1 |

**Result:** `number`; unit: dimensionless integers. The number of different prime factors.

**Errors:**

- `invalid_input`: n is 0. Use n >= 1.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.omega(12n));
```

```text
2
```

**Method:** It splits n into prime factors and counts them once each.

### `bigOmega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Call:** `m.f64.bigOmega(n: bigint): number`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `bigint` | dimensionless integer | Number to test | 1 to 2^64 - 1 |

**Result:** `number`; unit: dimensionless integers. The number of prime factors with repeats.

**Errors:**

- `invalid_input`: n is 0. Use n >= 1.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.bigOmega(12n));
```

```text
3
```

**Method:** It splits n into prime factors and adds the powers.

### `binomialTransform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Call:** `m.f64.binomialTransform(a: readonly bigint[], out: number): readonly bigint[]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `readonly bigint[]` | whole numbers | Input terms | At most 128 signed 128-bit terms |
| `out` | `number` | elements | Output capacity | At least the input length N |

**Result:** `readonly bigint[]`; unit: dimensionless integers. The returned array contains the output terms. The array holds the transformed terms.

Only the first N output elements are terms. N is the input length.

**Errors:**

- `invalid_input`: The input has more than 128 terms, or the output capacity is too short. Use at most 128 terms and output capacity >= N.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.binomialTransform([1n, 1n, 1n, 1n], 4).join(", "));
```

```text
1, 2, 4, 8
```

**Method:** It sums each term with its binomial weight, with checked arithmetic.

### `inverseBinomialTransform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Call:** `m.f64.inverseBinomialTransform(a: readonly bigint[], out: number): readonly bigint[]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `readonly bigint[]` | whole numbers | Input terms | At most 128 signed 128-bit terms |
| `out` | `number` | elements | Output capacity | At least the input length N |

**Result:** `readonly bigint[]`; unit: dimensionless integers. The returned array contains the output terms. The array holds the original terms.

Only the first N output elements are terms. N is the input length.

**Errors:**

- `invalid_input`: The input has more than 128 terms, or the output capacity is too short. Use at most 128 terms and output capacity >= N.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.inverseBinomialTransform([1n, 2n, 4n, 8n], 4).join(", "));
```

```text
1, 1, 1, 1
```

**Method:** It sums each term with its binomial weight and an alternating sign.

### `mobiusTransform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Call:** `m.f64.mobiusTransform(a: readonly bigint[], out: number): readonly bigint[]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `readonly bigint[]` | whole numbers | Input terms | Signed 128-bit terms, indexed from 1 |
| `out` | `number` | elements | Output capacity | At least the input length N |

**Result:** `readonly bigint[]`; unit: dimensionless integers. The returned array contains the output terms. The array holds the transformed terms.

Only the first N output elements are terms. N is the input length.

**Errors:**

- `invalid_input`: The output capacity is less than the input length N. Use output capacity >= N.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.mobiusTransform([1n, 2n, 3n, 4n], 4).join(", "));
```

```text
1, 1, 2, 2
```

**Method:** It sums each term with the Moebius value of the quotient.

### `inverseMobiusTransform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Call:** `m.f64.inverseMobiusTransform(a: readonly bigint[], out: number): readonly bigint[]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `readonly bigint[]` | whole numbers | Input terms | Signed 128-bit terms, indexed from 1 |
| `out` | `number` | elements | Output capacity | At least the input length N |

**Result:** `readonly bigint[]`; unit: dimensionless integers. The returned array contains the output terms. The array holds the summed terms.

Only the first N output elements are terms. N is the input length.

**Errors:**

- `invalid_input`: The output capacity is less than the input length N. Use output capacity >= N.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.inverseMobiusTransform([1n, 1n, 1n, 1n], 4).join(", "));
```

```text
1, 2, 2, 3
```

**Method:** It adds the terms at every divisor of each place.

### `eulerTransform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Call:** `m.f64.eulerTransform(a: readonly bigint[], out: number, work: number): readonly bigint[]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `readonly bigint[]` | whole numbers | Input terms | Signed 128-bit terms, indexed from 1 |
| `out` | `number` | elements | Output capacity | At least the input length N |
| `work` | `number` | elements | Temporary storage capacity | At least N elements |

**Result:** `readonly bigint[]`; unit: dimensionless integers. The returned array contains the output terms. `result[0]` holds the first output term (index 1).

Only the first N output elements are terms. N is the input length.

**Errors:**

- `invalid_input`: The output or work capacity is less than the input length N. Use both capacities >= N.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.eulerTransform([1n, 1n, 1n, 1n], 4, 4).join(", "));
```

```text
1, 2, 3, 5
```

**Method:** It builds the output with a sum over divisors and an exact division.

### `inverseEulerTransform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Call:** `m.f64.inverseEulerTransform(b: readonly bigint[], out: number, work: number): readonly bigint[]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `readonly bigint[]` | whole numbers | Input terms | Signed 128-bit terms, indexed from 1 |
| `out` | `number` | elements | Output capacity | At least the input length N |
| `work` | `number` | elements | Temporary storage capacity | At least N elements |

**Result:** `readonly bigint[]`; unit: dimensionless integers. The returned array contains the output terms. `result[0]` holds the first recovered term (index 1).

Only the first N output elements are terms. N is the input length.

**Errors:**

- `invalid_input`: The output or work capacity is less than the input length N. Use both capacities >= N.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.inverseEulerTransform([1n, 2n, 3n, 5n], 4, 4).join(", "));
```

```text
1, 1, 1, 1
```

**Method:** It solves for each term in turn with exact arithmetic.

### `berlekampMassey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Call:** `m.f64.berlekampMassey(seq: readonly bigint[], p: bigint, out: number, work: number): readonly bigint[]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `readonly bigint[]` | whole numbers | Observed terms | Each term is from 0 to p - 1 |
| `p` | `bigint` | dimensionless integer | Modulus (divisor for remainders) | Prime, 2 to 2^64 - 1 |
| `out` | `number` | elements | Output capacity | At least N = seq.length elements |
| `work` | `number` | elements | Temporary storage capacity | At least 2*N + 2 elements |

**Result:** `readonly bigint[]`; unit: dimensionless integers. The returned array contains the L coefficients, previous term first. It has no separate length field.

**Errors:**

- `invalid_input`: p is not prime, a term is at least p, or a capacity is too short. Use prime p, terms below p, output capacity >= N, and work capacity >= 2*N + 2.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.berlekampMassey([0n, 1n, 1n, 2n, 3n, 5n], 101n, 6, 14).join(", "));
```

```text
1, 1
```

**Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

### `guessLinearRecurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Call:** `m.f64.guessLinearRecurrence(seq: readonly bigint[], out: number, work: number): readonly bigint[] | null`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `readonly bigint[]` | whole numbers | Observed terms | Signed 128-bit terms |
| `out` | `number` | elements | Output capacity | At least N = seq.length elements |
| `work` | `number` | elements | Temporary storage capacity | At least 5*N + 2 elements |

**Result:** `readonly bigint[] | null`; unit: dimensionless integers. The returned array contains the L coefficients, previous term first. It has no separate length field. `null` means that no rule was found. A rule requires 2*L <= seq.length.

**Errors:**

- `invalid_input`: A capacity is too short. Use output capacity >= N and work capacity >= 5*N + 2.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.guessLinearRecurrence([0n, 1n, 1n, 2n, 3n, 5n], 6, 32)?.join(", ") ?? "no rule");
```

```text
1, 1
```

**Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

### `linearRecurrenceNth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Call:** `m.f64.linearRecurrenceNth(coeffs: readonly bigint[], init: readonly bigint[], n: bigint, work: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `readonly bigint[]` | whole numbers | Rule coefficients, previous term first | Nonempty, length L |
| `init` | `readonly bigint[]` | whole numbers | Initial terms | Exactly L terms |
| `n` | `bigint` | dimensionless integer | Zero-based term index | 0 to 2^64 - 1 |
| `work` | `number` | elements | Temporary storage capacity | At least L elements |

**Result:** `bigint`; unit: dimensionless integers. The exact term a(n) as an signed 128-bit integer.

This method takes n steps. Use a modest index for this exact form.

**Errors:**

- `invalid_input`: The coefficient list is empty, the initial list has a different length, or work is too short. Use L >= 1 coefficients, L initial terms, and work capacity >= L.
- `overflow`: The result or a checked intermediate exceeds its integer range. Reduce the input size or values.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.linearRecurrenceNth([1n, 1n], [0n, 1n], 10n, 2));
```

```text
55n
```

**Method:** It runs the rule n times with checked arithmetic.

### `linearRecurrenceNthMod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Call:** `m.f64.linearRecurrenceNthMod(coeffs: readonly bigint[], init: readonly bigint[], n: bigint, p: bigint, work: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `readonly bigint[]` | whole numbers | Rule coefficients, previous term first | Nonempty, length L; each term from 0 to p - 1 |
| `init` | `readonly bigint[]` | whole numbers | Initial terms | Exactly L terms; each from 0 to p - 1 |
| `n` | `bigint` | dimensionless integer | Zero-based term index | 0 to 2^64 - 1 |
| `p` | `bigint` | dimensionless integer | Modulus (divisor for remainders) | 2 to 2^64 - 1; need not be prime |
| `work` | `number` | elements | Temporary storage capacity | At least 4*L elements |

**Result:** `bigint`; unit: dimensionless integers. The term a(n) modulo `p`.

**Errors:**

- `invalid_input`: p is less than 2, a term is at least p, the lists have invalid lengths, or work is too short. Use p >= 2, all terms below p, L >= 1 coefficients, L initial terms, and work capacity >= 4*L.
- `bad_call`: An argument has the wrong type or integer range, or the encoded call exceeds 16777216 slots. Correct its type, range or size.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.linearRecurrenceNthMod([1n, 1n], [0n, 1n], 100n, 101n, 8));
```

```text
0n
```

**Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

### `motzkin`

**In plain words:** Tells you the Motzkin number: the count of ways to draw non-crossing chords between n points on a line. The list starts 1, 1, 2, 4, 9, 21.

**Call:** `m.f64.motzkin(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Index | 0 to 2^32 - 1 |

**Result:** `bigint`; unit: dimensionless integers. The exact number as an unsigned 64-bit integer.

**Errors:**

- `overflow`: The number does not fit 64 bits. Use `motzkinU128`.
- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.motzkin(5));
```

```text
21n
```

**Method:** It sums C(n, 2k) times the Catalan number k, with checked arithmetic.

### `motzkinU128`

**In plain words:** Tells you the Motzkin number, with a result of up to 128 bits.

**Call:** `m.f64.motzkinU128(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Index | 0 to 2^32 - 1 |

**Result:** `bigint`; unit: dimensionless integers. The exact number as an unsigned 128-bit integer.

**Errors:**

- `overflow`: The number does not fit 128 bits.
- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.motzkinU128(9));
```

```text
835n
```

**Method:** The same as `motzkin`, in 128 bits.

### `schroederLarge`

**In plain words:** Tells you the large Schröder number: the count of lattice paths from one corner of a square grid to the other that stay on one side of the diagonal, with diagonal steps. The list starts 1, 2, 6, 22, 90.

**Call:** `m.f64.schroederLarge(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Index | 0 to 2^32 - 1 |

**Result:** `bigint`; unit: dimensionless integers. The exact number as an unsigned 64-bit integer.

**Errors:**

- `overflow`: The number does not fit 64 bits. Use `schroederLargeU128`.
- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.schroederLarge(3));
```

```text
22n
```

**Method:** It sums C(n + k, 2k) times the Catalan number k, with checked arithmetic.

### `schroederLargeU128`

**In plain words:** Tells you the large Schröder number, with a result of up to 128 bits.

**Call:** `m.f64.schroederLargeU128(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Index | 0 to 2^32 - 1 |

**Result:** `bigint`; unit: dimensionless integers. The exact number as an unsigned 128-bit integer.

**Errors:**

- `overflow`: The number does not fit 128 bits.
- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.schroederLargeU128(3));
```

```text
22n
```

**Method:** The same as `schroederLarge`, in 128 bits.

### `schroederSmall`

**In plain words:** Tells you the small Schröder number, which is half of the large one for n of 1 or more. The list starts 1, 1, 3, 11, 45.

**Call:** `m.f64.schroederSmall(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Index | 0 to 2^32 - 1 |

**Result:** `bigint`; unit: dimensionless integers. The exact number as an unsigned 64-bit integer.

**Errors:**

- `overflow`: The number does not fit 64 bits. Use `schroederSmallU128`.
- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.schroederSmall(3));
```

```text
11n
```

**Method:** It halves the large Schröder number (1 for n = 0).

### `schroederSmallU128`

**In plain words:** Tells you the small Schröder number, with a result of up to 128 bits.

**Call:** `m.f64.schroederSmallU128(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Index | 0 to 2^32 - 1 |

**Result:** `bigint`; unit: dimensionless integers. The exact number as an unsigned 128-bit integer.

**Errors:**

- `overflow`: The number does not fit 128 bits.
- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.schroederSmallU128(3));
```

```text
11n
```

**Method:** The same as `schroederSmall`, in 128 bits.

### `zigzag`

**In plain words:** Tells you the Euler zigzag number: the count of up-down orderings of n things. The list starts 1, 1, 1, 2, 5, 16, 61.

**Call:** `m.f64.zigzag(n: number, work: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Index | 0 to 2^32 - 1 |
| `work` | `number` | elements | Temporary storage capacity | At least `zigzagWorkLen(n)` |

**Result:** `bigint`; unit: dimensionless integers. The exact number as an unsigned 64-bit integer.

**Errors:**

- `invalid_input`: `work` is too short. Use `zigzagWorkLen(n)` elements.
- `overflow`: The number does not fit 64 bits (n above 24). Use `zigzagU128`.
- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.zigzag(5, 12));
```

```text
16n
```

**Method:** It builds the Seidel triangle row by row with checked arithmetic.

### `zigzagU128`

**In plain words:** Tells you the Euler zigzag number, with a result of up to 128 bits (n up to 38).

**Call:** `m.f64.zigzagU128(n: number, work: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Index | 0 to 2^32 - 1 |
| `work` | `number` | elements | Temporary storage capacity | At least `zigzagWorkLen(n)` |

**Result:** `bigint`; unit: dimensionless integers. The exact number as an unsigned 128-bit integer.

**Errors:**

- `invalid_input`: `work` is too short. Use `zigzagWorkLen(n)` elements.
- `overflow`: The number does not fit 128 bits.
- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.zigzagU128(5, 12));
```

```text
16n
```

**Method:** The same as `zigzag`, in 128 bits.

### `zigzagWorkLen`

**In plain words:** Tells you how many work elements `zigzag`, `zigzagU128`, `bernoulli` and `genocchi` need for n. The answer is 2 (n + 1).

**Call:** `m.f64.zigzagWorkLen(n: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Index | 0 to 2^32 - 1 |

**Result:** `bigint`; unit: elements (not bytes).

**Errors:**

- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.zigzagWorkLen(5));
```

```text
12n
```

**Method:** It computes 2 (n + 1).

### `bernoulli`

**In plain words:** Tells you the Bernoulli number as a reduced fraction. B(1) is -1/2. It works for n up to 38.

**Call:** `m.f64.bernoulli(n: number, work: number): Fraction`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Index | 0 to 2^32 - 1 |
| `work` | `number` | elements | Temporary storage capacity | At least `zigzagWorkLen(n)` |

**Result:** `Fraction`: an object with `numerator` (signed 128-bit `bigint`) and `denominator` (positive unsigned 128-bit `bigint`); unit: dimensionless.

**Errors:**

- `invalid_input`: `work` is too short. Use `zigzagWorkLen(n)` elements.
- `overflow`: A step or the result does not fit 128 bits (n above 38).
- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.bernoulli(16, 34));
```

```text
{ numerator: -3617n, denominator: 510n }
```

**Method:** It links the number to the zigzag number and reduces the fraction.

### `genocchi`

**In plain words:** Tells you the Genocchi number. The list starts 0, 1, -1, 0, 1, 0, -3. It works for n up to 38.

**Call:** `m.f64.genocchi(n: number, work: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | dimensionless integer | Index | 0 to 2^32 - 1 |
| `work` | `number` | elements | Temporary storage capacity | At least `zigzagWorkLen(n)` |

**Result:** `bigint`; unit: dimensionless integers. The exact number as a signed 128-bit integer.

**Errors:**

- `invalid_input`: `work` is too short. Use `zigzagWorkLen(n)` elements.
- `overflow`: A step or the result does not fit 128 bits (n above 38).
- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.genocchi(8, 18));
```

```text
17n
```

**Method:** It links the number to the zigzag number with checked arithmetic.

### `primeCountWorkLen`

**In plain words:** Tells you how many work elements `primeCount` needs for x. The answer is 2 (floor(sqrt(x)) + 1).

**Call:** `m.f64.primeCountWorkLen(x: bigint): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `bigint` | dimensionless integer | Upper bound | 0 to 2^64 - 1 |

**Result:** `bigint`; unit: elements (not bytes).

**Errors:**

- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.primeCountWorkLen(100n));
```

```text
22n
```

**Method:** It computes 2 (floor(sqrt(x)) + 1).

### `primeCount`

**In plain words:** Tells you how many primes are at most x.

**Call:** `m.f64.primeCount(x: bigint, work: number): bigint`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `bigint` | dimensionless integer | Upper bound | 0 to 2^64 - 1 |
| `work` | `number` | elements | Temporary storage capacity | At least `primeCountWorkLen(x)` |

**Result:** `bigint`; unit: dimensionless integers. The number of primes up to x.

**Errors:**

- `invalid_input`: `work` is too short. Use `primeCountWorkLen(x)` elements.
- `bad_call`: An argument has the wrong type or range. Correct it.

**Example:**

```js
import { load } from '@ricemath/sequences';
const m = await load();
console.log(m.f64.primeCount(100n, 22));
```

```text
25n
```

**Method:** It counts the primes exactly in the caller work memory, with no allocation.

## Errors

A failed sequence call throws `SequencesError`.
Its `code` is `invalid_input`, `overflow`, `no_value`, `null_pointer`, `panic`,
`unknown_error` or `bad_call`.
An unexpected internal error must be reported with the call and its detail text. The per-function sections give the input causes.
`status` is the encoded numeric status. Use `code` to select an error kind.
`STATUS` exports the kind numbers. `bad_call` has status 100.
`input` names the argument. `reason` explains the error.
`detail` is an error record, or `null` for wrapper errors.
It has `code`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value`,
`field` and `reason`. `set` marks which numeric fields are present.
Current core errors supply text and leave the numeric context zero.

`load()` returns a Promise. File access, fetch and compilation errors can reject it.
A WebAssembly panic can throw `WebAssembly.RuntimeError`.
These loading errors and traps are not always `SequencesError`.

## Number types

`number` inputs are whole numbers from 0 to 2^32 - 1.
Unsigned `bigint` values fit 64 bits, except `fibonacciIndex` accepts 128 bits.
Signed transform and exact recurrence terms fit -2^127 to 2^127 - 1.
Modular recurrence and Berlekamp-Massey terms fit 0 to 2^64 - 1.
Unsigned scalar sequence results fit 0 to 2^64 - 1.
Lists contain `bigint` values. Returned lists are frozen arrays.
There is no single-precision variant. Do not round results with `Math.fround`.
Each buffer has at most 16777216 elements. The encoded argument count has the same limit.
Each wide value uses two slots, so the total slot limit can apply first.
Use one loaded instance per thread. Each `load` creates independent memory.
Calls on one instance use its buffers synchronously. Results are copied before the next call.

## Accuracy

Every successful result is exact. The largest observed integer error is 0.
The checks compare the native binding and WebAssembly result bits for 2698 generated cases.
The core checks compare exact integers computed from the definitions and a second exact method.
Where available, they also compare values from SymPy.
These comparisons use equality. They are not a speed measurement or a proof for all inputs.

Not in this language yet: `is_prime_u128`, `factor`, `factor_u128`, `radical`, `abc_quality`. The WebAssembly module calls the C library, and the C library does not have these five functions yet. They follow in the task for `capi/`.

## Release notes

- **Current documentation:** Each function has a plain-language guide.
- **0.1.1 (2026-12-12):** First npm release of `@ricemath/sequences`.
  It includes the WebAssembly module, all 51 functions and TypeScript declarations.

[Full release notes](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Help

[Report a problem or ask a question](https://github.com/ricemath/ricemath-sequences/issues).

## Technical notes

Every number comes from the packaged `.wasm` file. The wrapper only passes values in and out.
`load` accepts an `ArrayBuffer`, an `ArrayBufferView` or a compiled `WebAssembly.Module`.
It returns `version`, `exports`, `functionNames` and `f64`.
`exports` holds the raw module exports.
`m.f64.call(coreName, args)` calls a function by its underscore-separated core name.
Its result has the same type as the named member. Wrong names or arguments give `bad_call`.

[The module guide](https://github.com/ricemath/ricemath-sequences/blob/main/docs/wasm.md) describes the build, memory layout and binding checks.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
