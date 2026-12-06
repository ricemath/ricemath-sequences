# Excel Office.js add-in

## Status

The Office.js add-in exposes all 38 sequence functions in the `SEQUENCES` namespace.
Nothing is published to AppSource or npm. The native XLL chain follows this Office.js
chain; it is a separate binding, not a requirement for this add-in.

## Functions

Enter formulas as `=SEQUENCES.FIBONACCI(10)`. All arguments and results are
**dimensionless**: indices, counts, terms, coefficients, residues, or buffer lengths.
The table lists arguments in formula order and the Rust function behind each Excel id.

Excel numeric inputs are double precision only (IEEE 754 binary64); there is no
single precision variant. Inputs must be finite integers within their stated range.
Excel may round an integer before the add-in receives it, especially above 2^53.
The add-in computes with the integer represented by that double, so it cannot recover
lost input digits. Text inputs are not an arbitrary-precision input interface.

Scalar results and spilled column entries are numbers through magnitude 2^53;
integers with larger magnitudes are returned as exact decimal digit text. This keeps
result digits, but converting that text back to an Excel number can lose precision.
Primality returns `TRUE` or `FALSE`. Results and checked intermediate operations
must fit the Rust binding's integer type; unsigned sequence results use u64, signed
transforms and exact recurrences use i128. See [the wasm guide](wasm.md) for the ABI.

In the table, u32 spans 0 through 4294967295. The largest Excel double in the u64
input domain is 2^64 - 2048, and in the u128 domain it is 2^128 - 2^75. For i128
ranges, Excel inputs span -2^127 through 2^127 - 2^74. These are representable
endpoints, not a promise that every intervening integer can be expressed in Excel.

Range arguments are flattened row by row. `N` means the flattened input length;
`L` is the recurrence order (coefficient count). `out` and `work` are numeric buffer
lengths, not worksheet ranges; each is an integer from 0 through 16777216, with
additional minimums below. The wrapper also limits total encoded argument slots.
Array functions return a single column to spill into empty cells. Prefixes start
at index zero except primes (which start at 2); Euler and Moebius transforms use
one-based terms, while binomial transforms use zero-based terms.

| Excel name (id) | Arguments, units and ranges (all dimensionless) | Rust function |
|---|---|---|
| `SEQUENCES.TOTIENT` | `n`: Integer count, 1 through u64::MAX (largest Excel input 2^64 - 2048). | `arithmetic::totient` |
| `SEQUENCES.MOBIUS` | `n`: Integer count, 1 through u64::MAX (largest Excel input 2^64 - 2048). | `arithmetic::mobius` |
| `SEQUENCES.DIVISOR_COUNT` | `n`: Integer count, 1 through u64::MAX (largest Excel input 2^64 - 2048). | `arithmetic::divisor_count` |
| `SEQUENCES.DIVISOR_SIGMA` | `k`: Dimensionless integer exponent, 0 through u32::MAX (4294967295).; `n`: Integer count, 1 through u64::MAX (largest Excel input 2^64 - 2048). | `arithmetic::divisor_sigma` |
| `SEQUENCES.OMEGA` | `n`: Integer count, 1 through u64::MAX; largest Excel input 2^64 - 2048. | `arithmetic::omega` |
| `SEQUENCES.BIG_OMEGA` | `n`: Integer count, 1 through u64::MAX; largest Excel input 2^64 - 2048. | `arithmetic::big_omega` |
| `SEQUENCES.BINOMIAL` | `n`: Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048.; `k`: Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `combinatorial::binomial` |
| `SEQUENCES.CATALAN` | `n`: Integer index or count, 0 through u32::MAX (4294967295). | `combinatorial::catalan` |
| `SEQUENCES.BELL` | `n`: Integer index or count, 0 through u32::MAX (4294967295). | `combinatorial::bell` |
| `SEQUENCES.STIRLING2` | `n`: Integer element count, 0 through 65535.; `k`: Integer index or count, 0 through u32::MAX (4294967295). | `combinatorial::stirling2` |
| `SEQUENCES.STIRLING1` | `n`: Integer element count, 0 through 65535.; `k`: Integer index or count, 0 through u32::MAX (4294967295). | `combinatorial::stirling1` |
| `SEQUENCES.FACTORIAL` | `n`: Integer index or count, 0 through u32::MAX (4294967295). | `elementary::factorial` |
| `SEQUENCES.DOUBLE_FACTORIAL` | `n`: Integer index or count, 0 through u32::MAX (4294967295). | `elementary::double_factorial` |
| `SEQUENCES.SUBFACTORIAL` | `n`: Integer index or count, 0 through u32::MAX (4294967295). | `elementary::subfactorial` |
| `SEQUENCES.POLYGONAL` | `s`: Integer side count, 3 through u32::MAX (4294967295).; `n`: Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `elementary::polygonal` |
| `SEQUENCES.PYRAMIDAL` | `s`: Integer side count, 3 through u32::MAX (4294967295).; `n`: Integer index or count, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `elementary::pyramidal` |
| `SEQUENCES.FIBONACCI` | `n`: Integer index or count, 0 through u32::MAX (4294967295). | `fibonacci::fibonacci` |
| `SEQUENCES.POLYGONAL_INDEX` | `s`: Integer side count, 3 through u32::MAX (4294967295).; `x`: Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `elementary::polygonal_index` |
| `SEQUENCES.BERLEKAMP_MASSEY` | `seq`: Integer residue range, row by row; each value from 0 through p - 1.; `p`: Integer prime, 2 through u64::MAX; largest Excel input 2^64 - 2048.; `out`: Integer buffer length, at least the number N of residues, at most 16777216.; `work`: Integer scratch length, at least 2 N + 2, at most 16777216. | `berlekamp_massey::berlekamp_massey` |
| `SEQUENCES.EULER_TRANSFORM` | `a`: Integer range in i128, row by row, indexed from one.; `out`: Integer output length, at least the input length, at most 16777216.; `work`: Integer scratch length, at least the input length, at most 16777216. | `euler_transform::euler_transform` |
| `SEQUENCES.INVERSE_EULER_TRANSFORM` | `b`: Integer range in i128, row by row, indexed from one.; `out`: Integer output length, at least the input length, at most 16777216.; `work`: Integer scratch length, at least the input length, at most 16777216. | `euler_transform::inverse_euler_transform` |
| `SEQUENCES.LUCAS` | `n`: Integer index, 0 through u32::MAX (4294967295). | `fibonacci::lucas` |
| `SEQUENCES.FIBONACCI_INTO` | `out`: Integer term count, 0 through 16777216; u64 holds at most 94 terms. | `fibonacci::fibonacci_into` |
| `SEQUENCES.FIBONACCI_INDEX` | `x`: Integer value, 0 through u128::MAX; largest Excel input 2^128 - 2^75. | `fibonacci::fibonacci_index` |
| `SEQUENCES.GUESS_LINEAR_RECURRENCE` | `seq`: Integer range in i128, row by row.; `out`: Integer coefficient buffer length, at least N terms, at most 16777216.; `work`: Integer scratch length, at least 5 N + 2, at most 16777216. | `guess::guess_linear_recurrence` |
| `SEQUENCES.LINEAR_RECURRENCE_NTH` | `coeffs`: Nonempty integer coefficient range in i128, row by row, length L.; `init`: Integer initial term range in i128, row by row, exactly L terms.; `n`: Integer index, 0 through u64::MAX; largest Excel input 2^64 - 2048.; `work`: Integer scratch length, at least L, at most 16777216. | `linear_recurrence::linear_recurrence_nth` |
| `SEQUENCES.LINEAR_RECURRENCE_NTH_MOD` | `coeffs`: Nonempty integer residue range, row by row, 0 through p - 1, length L.; `init`: Integer residue range, row by row, 0 through p - 1, exactly L terms.; `n`: Integer index, 0 through u64::MAX; largest Excel input 2^64 - 2048.; `p`: Integer modulus, 2 through u64::MAX; largest Excel input 2^64 - 2048.; `work`: Integer scratch length, at least 4 L, at most 16777216. | `linear_recurrence::linear_recurrence_nth_mod` |
| `SEQUENCES.PARTITIONS_INTO` | `out`: Integer term count, 0 through 16777216; u64 holds at most 417 terms. | `partitions::partitions_into` |
| `SEQUENCES.DISTINCT_PARTITIONS_INTO` | `out`: Integer term count, 0 through 16777216; u64 holds at most 792 terms. | `partitions::distinct_partitions_into` |
| `SEQUENCES.IS_PRIME` | `n`: Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `primes::is_prime` |
| `SEQUENCES.NEXT_PRIME` | `n`: Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `primes::next_prime` |
| `SEQUENCES.PREV_PRIME` | `n`: Integer value, 0 through u64::MAX; largest Excel input 2^64 - 2048. | `primes::prev_prime` |
| `SEQUENCES.PRIMES_INTO` | `out`: Integer prime count, 0 through 16777216. | `primes::primes_into` |
| `SEQUENCES.NTH_PRIME` | `n`: Integer index, 1 through u32::MAX (4294967295). | `primes::nth_prime` |
| `SEQUENCES.BINOMIAL_TRANSFORM` | `a`: Integer range in i128, row by row, at most 128 terms.; `out`: Integer output length, at least the input length, at most 16777216. | `transform::binomial_transform` |
| `SEQUENCES.INVERSE_BINOMIAL_TRANSFORM` | `a`: Integer range in i128, row by row, at most 128 terms.; `out`: Integer output length, at least the input length, at most 16777216. | `transform::inverse_binomial_transform` |
| `SEQUENCES.MOBIUS_TRANSFORM` | `a`: Integer range in i128, row by row, indexed from one.; `out`: Integer output length, at least the input length, at most 16777216. | `transform::mobius_transform` |
| `SEQUENCES.INVERSE_MOBIUS_TRANSFORM` | `a`: Integer range in i128, row by row, indexed from one.; `out`: Integer output length, at least the input length, at most 16777216. | `transform::inverse_mobius_transform` |

For `BERLEKAMP_MASSEY`, residues must be below the prime `p`. For
`LINEAR_RECURRENCE_NTH_MOD`, residues must be below `p`, which need not be prime.
`STIRLING1` and `STIRLING2` require n <= 65535 even though their JavaScript adapter
accepts u32 before the Rust domain check. Binomial coefficients with k > n are zero.
A valid input range does not guarantee a result fits: for example, `FACTORIAL(21)`
overwhelms u64 and produces `#VALUE!`.

## Errors

| Condition | Excel cell |
|---|---|
| Invalid input, including noninteger, nonfinite, out-of-range inputs and short buffers | `#NUM!` |
| No value: absent membership, no inferred recurrence, or previous prime at n <= 2 | `#NUM!` |
| Integer overflow, including a checked intermediate overflow | `#VALUE!` |
| Wrapper bad call or a reported panic status | `#VALUE!` |

The hover message is `input: reason`, for example `n: integer out of range` for
`=SEQUENCES.TOTIENT(0)`. When the reason is empty, the error kind is used instead,
for example `x: no_value` for absent membership. The runtime creates an Office
`CustomFunctions.Error` with that message. The Node example shows the cell code
and message together. `#N/A` is supported by the error factory but no current
sequence error maps to it. Unrelated JavaScript errors and wasm traps are rethrown;
they are not converted into sequence errors.

## How it works

The manifest declares namespace `SEQUENCES` and a long-lived shared runtime page,
`excel/src/functions.html`. That page loads Office.js and `register.js`. After
`Office.onReady`, registration fetches the local wasm module, calls `load`, installs
it with `setEngine`, sets the Office error factory, and associates every id with
its function adapter. One loaded instance serves synchronous calls in that runtime.

`excel/generated/functions.json` is generated from the JSDoc in
`excel/src/functions.ts` by `excel/tools/addin.mjs functions-json`. It supplies
Excel's names, descriptions, parameter shapes and result shapes. The check mode
compares it with the source; do not edit generated metadata by hand.

The adapters convert Excel doubles and row-major ranges into exact wrapper integers
and convert results back into numbers or digit text. `wasm/js/sequences.js` marshals
the numbered ABI of the Rust `wasm/` crate, which uses the C boundary and the core
sequence functions. There is no npm runtime dependency. The built directory includes
the compiled adapters, wrapper, wasm binary, page, metadata and manifest.

## Build and sideload

These are **owner steps**, not run by the gate as an Excel sideload. The gate builds
and checks files locally; it neither starts an HTTPS server nor opens Excel.
Use Node 22 or later with TypeScript available on `PATH`. Install the host tools
as described below before the build. The Rust wasm target must also be installed.

1. From the repository root, build and stage the wasm module:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-sequences-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_sequences_wasm.wasm target/wasm/ricemath_sequences_wasm.wasm
   ```

2. Build the add-in layout:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, using
   a locally trusted certificate. The manifest URLs beginning with
   `https://localhost:3000/` are sideload placeholders, not a deployed service.
   Preserve the directory layout so `/excel/src/functions.html`,
   `/excel/src/register.js`, `/excel/generated/functions.json`, and the adjacent
   wasm module resolve. The page also needs access to the hosted Office.js script.
4. In an Excel host that supports CustomFunctionsRuntime and SharedRuntime, use
   **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. The menu availability depends on the host
   and the owner's add-in policy. Enter `=SEQUENCES.FIBONACCI(10)` to check loading.
5. The online manifest validation is a separate owner check, outside the offline gate:

   ```sh
   office-addin-manifest validate target/excel/dist/excel/manifest.xml
   ```

   The owner supplies that validation tool separately. The local manifest checker
   checks the project's XML subset, namespace, version and resource paths; it is
   not a substitute for online validation or an Excel host check.

## Lint and tests

The owner installs host tooling outside this private package; no `npm install`
runs in the gate:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host prefix. Run `nice -n 10 tools/gate.sh`
from the checkout. A successful run ends with `GATE GREEN`. Its Excel steps are:

- Compare generated `functions.json` with the JSDoc.
- Run strict `tsc --noEmit` on source and tests, with erasable syntax, NodeNext,
  rewritten relative import extensions, and unchecked indexed access checking.
  The documentation test imports the example's formatter, so it is checked too.
- Scan lint exceptions; run ESLint with typescript-eslint strict checks on source
  and tests and Prettier on all of `excel/`.
- Check the manifest locally.
- Run every `excel/tests/*.test.ts` under Node with `--experimental-strip-types`,
  using `RICEMATH_SEQUENCES_WASM` and native `RICEMATH_SEQUENCES_RESULTS` from the gate.
- Build the add-in into `target/excel/dist`.

Exceptions, when needed, use only
`// eslint-disable-next-line <rule> -- <reason>`. This example needs none.
The Node tests need no Excel installation: they check dispatch, input boundaries,
errors, spilled range order, generated metadata, registration and build output.
Fixture replay compares all bound native rows by exact bits or mapped errors;
inputs that Excel cannot express exactly are checked through an injected wrapper.
The Rust tests separately validate the values against generated exact fixtures.

`excel/tests/docs.test.ts` checks every function id, the required guide sections,
the README link, the exact example source and every output line. A deliberate
in-memory change to an output line must fail with a `docs/excel.md:<line>` diagnostic.
To run only those documentation checks after building the wasm module:

```sh
RICEMATH_SEQUENCES_WASM="$PWD/target/wasm/ricemath_sequences_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

## Example

Run [the example](../excel/examples/example.ts) from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_sequences_wasm.wasm
```

Its first argument is the module path. It uses the same adapters as Excel, with
five formulas from different modules and two error cells. Numeric cells are
printed with 12 significant digits; exact digit-text cells retain all their digits.
Excel's number format may display fewer digits. Error messages shown beside the
codes are the hover messages, not extra worksheet cells.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell (12 significant digits; errors include hover message)
=SEQUENCES.FIBONACCI(10) | 55.0000000000
=SEQUENCES.BINOMIAL(10,3) | 120.000000000
=SEQUENCES.FACTORIAL(6) | 720.000000000
=SEQUENCES.TOTIENT(36) | 12.0000000000
=SEQUENCES.NEXT_PRIME(100) | 101.000000000
=SEQUENCES.TOTIENT(0) | #NUM!: n: integer out of range
=SEQUENCES.DIVISOR_SIGMA(128,2) | #VALUE!: : the divisor sum does not fit the output type
```

```ts
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/sequences.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export function display(value: number | string | boolean): string {
  if (typeof value === "number") return value.toPrecision(12);
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  return value;
}

function cell(fn: () => number | string): string {
  try {
    return display(fn());
  } catch (error: unknown) {
    if (error instanceof Error && /^#(?:NUM!|VALUE!):/u.test(error.message)) {
      return error.message;
    }
    throw error;
  }
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path)
    throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts module.wasm");
  setEngine(await load(await readFile(path)));
  const rows: readonly (readonly [string, () => number | string])[] = [
    ["=SEQUENCES.FIBONACCI(10)", (): number | string => functions.fibonacci(10)],
    ["=SEQUENCES.BINOMIAL(10,3)", (): number | string => functions.binomial(10, 3)],
    ["=SEQUENCES.FACTORIAL(6)", (): number | string => functions.factorial(6)],
    ["=SEQUENCES.TOTIENT(36)", (): number | string => functions.totient(36)],
    ["=SEQUENCES.NEXT_PRIME(100)", (): number | string => functions.next_prime(100)],
    ["=SEQUENCES.TOTIENT(0)", (): number | string => functions.totient(0)],
    ["=SEQUENCES.DIVISOR_SIGMA(128,2)", (): number | string => functions.divisor_sigma(128, 2)],
  ];
  console.log("Formula | Cell (12 significant digits; errors include hover message)");
  for (const [formula, fn] of rows) console.log(`${formula} | ${cell(fn)}`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main();
```
