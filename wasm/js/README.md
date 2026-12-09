# @ricemath/sequences

This package calculates exact integer sequences: number theory, combinatorics and linear recurrences.
Every number comes from the packaged `.wasm` file.
The JavaScript wrapper only passes values in and out. It calculates nothing.

## Install

```sh
npm install @ricemath/sequences
```

Use Node 22 or later.
The package is an ES module only.
The package has no dependencies.

## Example (Node)

```js
import { load, SequencesError } from '@ricemath/sequences';

const m = await load(); // loads sequences.wasm from the package
console.log(m.f64.fibonacci(90)); // 2880067194370816120n
console.log(m.f64.binomial(10n, 3n)); // 120n
try {
  m.f64.factorial(100); // the result does not fit the result type
} catch (e) {
  if (e instanceof SequencesError) console.log(e.code); // overflow
}
```

## Example (browser)

Call `load()` with no argument.
In a browser, it fetches `sequences.wasm` from the folder of `sequences.js`.
A bundler can move the `.wasm` file.
Then you get the bytes yourself and pass them to `load`.
You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/sequences';

const bytes = await (await fetch('/assets/sequences.wasm')).arrayBuffer();
const m = await load(bytes); // or load(await WebAssembly.compileStreaming(fetch(url)))
console.log(m.f64.totient(36n)); // 12n
```

## Functions

All functions are members of `m.f64`. `m.f64.call(name, args)` calls a function by its core name.

| Function | What it gives |
|---|---|
| `totient`, `mobius`, `divisorCount`, `divisorSigma`, `omega`, `bigOmega` | Arithmetic functions of one integer. |
| `binomial`, `catalan`, `bell`, `stirling1`, `stirling2` | Counting numbers. |
| `factorial`, `doubleFactorial`, `subfactorial` | Factorial family. |
| `polygonal`, `pyramidal`, `polygonalIndex` | Figurate numbers and their index. |
| `fibonacci`, `lucas`, `fibonacciInto`, `fibonacciIndex` | Fibonacci and Lucas numbers. |
| `partitionsInto`, `distinctPartitionsInto` | Partition counts, as a list. |
| `primesInto`, `isPrime`, `nextPrime`, `prevPrime`, `nthPrime` | Primes. |
| `berlekampMassey`, `guessLinearRecurrence`, `linearRecurrenceNth`, `linearRecurrenceNthMod` | Linear recurrences. |
| `eulerTransform`, `inverseEulerTransform`, `binomialTransform`, `inverseBinomialTransform`, `mobiusTransform`, `inverseMobiusTransform` | Sequence transforms. |

`load()` also returns `version`, `exports` (the raw module exports) and `functionNames`.

## Errors

Every error is a `SequencesError`.
It has `status`, `code`, `input`, `reason` and `detail`.
The `code` is the name of the error kind, for example `invalid_input`, `overflow` or `no_value`.
The numbers of `status` are in the exported `STATUS` object.
An overflow is always an error. The package never gives a rounded value.
A wrong call, such as an unknown function name or a wrong argument type, gives `status` 100 and `code` `bad_call`.

## Numbers and accuracy

Arguments and results of 64 bits or more are `bigint`.
Small counts, such as `n` of `fibonacci`, are `number`.
List arguments are arrays of `bigint`.
The arguments `out` and `work` are lengths, not buffers.
Every successful result is exact.
The checks use integer equality, not an error tolerance.
The results are not a speed benchmark or a proof for all inputs.

## Documentation

The full guide is at https://github.com/ricemath/ricemath-sequences/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).
