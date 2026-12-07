# @ricemath/sequences

Exact integer sequences (number theory, combinatorics, recurrences) as a WebAssembly module with a
small JavaScript wrapper. The module does all the arithmetic; the wrapper computes nothing. Every
result is exact: 64-bit and 128-bit values are `bigint`, and an overflow is an error, never a
rounded value.

## Install

```sh
npm install @ricemath/sequences
```

Node 22 or later. The package has no dependencies.

## Example (Node)

```js
import { load, SequencesError } from '@ricemath/sequences';

const m = await load(); // loads the sequences.wasm file of the package
console.log(m.version);
console.log(m.f64.fibonacci(90)); // 2880067194370816120n
try {
  m.f64.factorial(100); // does not fit u128
} catch (e) {
  if (e instanceof SequencesError) console.log(e.code); // overflow
}
```

`load(bytes)` also takes the module bytes or a compiled `WebAssembly.Module`, for example in a
browser or a bundler that serves the `.wasm` file itself. In a browser, `load()` with no argument
fetches `sequences.wasm` next to `sequences.js`.

The functions, the argument types and the error model are in
[docs/wasm.md](https://github.com/ricemath/ricemath-sequences-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).
