# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: numbered module and native tests | done |
| 2: JavaScript wrapper | done |
| 3: wrapper types and fixture gate | done |
| 4: wrapper guide and example | done |

## Install from npm

Run this command in your project:

```sh
npm install @ricemath/sequences
```

Use Node 22 or later. The package is an ES module only.
The npm page is https://www.npmjs.com/package/@ricemath/sequences.
The source is at https://github.com/ricemath/ricemath-sequences.

## Build

The owner installs the target once with `rustup target add wasm32-unknown-unknown`.
From the repository root, build the module without network access:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-sequences-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_sequences_wasm.wasm`.
The gate also copies it to `target/wasm/ricemath_sequences_wasm.wasm`.

## Use from Node

Use Node 22 or later. From the repository root, run the supplied ES module:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_sequences_wasm.wasm
```

The example reads the path from `process.argv[2]`, reads its bytes with
`readFile` from `node:fs/promises`, and passes them to `load` imported from
`./sequences.js`. Call functions through the returned `f64` object. See the
member table below for argument types and buffer lengths. Catch `SequencesError`
to inspect `status`, `code`, `input`, and `reason`.

## Rules

- Use one instance per thread. Each `load` creates independent memory; calls on
  an instance use its shared argument, result, and error buffers synchronously.
- The WebAssembly import list is empty: instantiate with `{}`. There is no WASI,
  wasm-bindgen, network, or host callback requirement. The wrapper exports
  `STATUS`, `SequencesError`, and `load`.
- This integer API has no f32 variant. f32 rounding (for example, `Math.fround`)
  can lose integer bits; never apply it to ABI slots or exact results. The f64
  slots carry integer bit patterns, not floating-point approximations.
- The value limit is 16,777,216 slots or elements per list/buffer, as specified
  below. The wrapper also limits the total encoded argument slot count. Integer
  results must fit their core type; overflow throws `SequencesError`.
- A panic traps as a `WebAssembly.RuntimeError`; the wrapper does not turn it
  into a `SequencesError` or retry the call.
- The package is private and not published. Use the local wrapper and module;
  no npm installation or runtime dependency is needed.

## Tests and proof of equal bits

`tools/gate.sh` builds the release module, copies it to `target/wasm/`, and runs
`wasm/tests/check-types.mjs` and `wasm/tests/replay.mjs` using Node's standard
library. The step prints `SKIPPED:` when Node or `wasm32-unknown-unknown` is absent.
The type check compares explicit JavaScript value exports with the imported
module and declarations, compares `Functions` with runtime members, and checks
that the package is private without dependencies.

The native `wasm/examples/fixture_results.rs` includes the generated fixture at
compile time and calls the same numbered ABI for every row. It checks success
or the fixture's error kind and field, applying the shared u64 overflow rule.
Malformed calls fail. Its tab-separated records are
`R f64 function-number function-name case-number argument-bits result-bits status field`,
where slots use comma-separated, 16-digit hexadecimal words, empty slots and
fields use `-`, and the last line is `END count`. Case numbers start at one.
The file is written to `target/wasm/fixture_results.tsv` for other binding replays.

Node checks that the module has no imports, loads it through `load`, writes
argument words with `DataView`, and compares every result word, full status and
detail field with native output. Integer slots that resemble NaNs are compared
by bits, without floating-point conversion. Missing function coverage, malformed
records and a wrong end count fail. Diagnostics stop after 20 differences.
Three named wrapper members are also compared with `f64.call`.
Success prints `types check:` and `wasm replay: 2698 fixture rows with equal bits`.
This proves native/wasm agreement; the core Rust fixture tests separately prove
agreement with the generated exact values.

## Module ABI

The module uses ordinary C exports and needs no wasm-bindgen.

All names below have prefix `rm_sequences_wasm_`. Pointers and counts are `u32`; `call` returns `i32`, and `status_name` accepts `i32`.

| Export | Arguments | Result |
|---|---|---|
| `args` | slot count | writable f64 argument address; 0 if count exceeds limit |
| `call` | function number | status; replaces results and detail |
| `result_ptr`, `result_len` | none | f64 result address and slot count |
| `error_ptr` | none | C error detail address |
| `function_count` | none | 51 |
| `function_name` | function number | terminated core name; 0 if unknown |
| `status_name` | status | terminated name, including `bad_call` |
| `version` | none | terminated core version |

Call `args`, refresh memory views, write slots, call `call`, refresh views again, and copy the results or detail. Allocations can grow memory and detach old views. Argument/result addresses last until the next allocation or call on this instance; names/version have static lifetime. Instances own their state; calls are synchronous. The native safe `call(function, args, out)` supports the same packets without pointers.

`U` is a u64 bit pattern in one f64 slot, even for small values. `I`/`H` are signed i128/unsigned u128 in two U slots, low word first, with two's complement for I. Write/read wide slots through `DataView.setBigUint64`/`getBigUint64` (little endian), never through JavaScript floating arithmetic, which can canonicalize NaN payloads. `N` is an ordinary numeric u32 slot; booleans and i8 results are ordinary numbers. Generic unsigned core functions select u64, as in the C ABI. `T[]` input means an N element-count prefix followed by T elements; out/work arguments are N lengths for module-owned buffers. Output arrays contain all requested entries, except inferred recurrences return only the first L coefficients. An option is `[0]` for absent or `[1,value]` for present; L is N. All lists and packets are limited to 16777216 slots/elements; malformed counts, extra/missing slots, and unknown numbers return 100 (`bad_call`) with no results. Core rules and overflow are unchanged.

Success is 0 with zeroed detail. Core errors use the full C status, including positions in the original **C** parameter list; see [C return codes](c-api.md#return-codes-and-details). The detail record is the C `RmSequencesErrorDetail`, 208 bytes, aligned to 8: `code:i32@0`, `set:u32@4`, `expected:u64@8`, `found:u64@16`, `index:u64@24`, `expected_value:f64@32`, `found_value:f64@40`, `field:char[32]@48`, `reason:char[128]@80`. Strings are terminated UTF-8. Status 100 sets only `code`. The linked C library also exposes its existing C symbols; use the numbered exports for this slot protocol. The JavaScript wrapper below implements this slot protocol.

| Number | Core function | Arguments | Results |
|---|---|---|---|
| 0 | totient | n:U | U |
| 1 | mobius | n:U | i8 |
| 2 | divisor_count | n:U | U |
| 3 | divisor_sigma | k:N, n:U | U |
| 4 | omega | n:U | N |
| 5 | big_omega | n:U | N |
| 6 | binomial | n:U, k:U | U |
| 7 | catalan | n:N | U |
| 8 | bell | n:N | U |
| 9 | stirling2 | n:N, k:N | U |
| 10 | stirling1 | n:N, k:N | U |
| 11 | berlekamp_massey | seq:U[], p:U, out:N, work:N | L, U[L] |
| 12 | factorial | n:N | U |
| 13 | double_factorial | n:N | U |
| 14 | subfactorial | n:N | U |
| 15 | polygonal | s:N, n:U | U |
| 16 | pyramidal | s:N, n:U | U |
| 17 | polygonal_index | s:N, x:U | option U |
| 18 | euler_transform | a:I[], out:N, work:N | I[out] |
| 19 | inverse_euler_transform | b:I[], out:N, work:N | I[out] |
| 20 | fibonacci | n:N | U |
| 21 | lucas | n:N | U |
| 22 | fibonacci_into | out:N | U[out] |
| 23 | fibonacci_index | x:H | option N |
| 24 | guess_linear_recurrence | seq:I[], out:N, work:N | option (L, I[L]) |
| 25 | linear_recurrence_nth | coeffs:I[], init:I[], n:U, work:N | I |
| 26 | linear_recurrence_nth_mod | coeffs:U[], init:U[], n:U, p:U, work:N | U |
| 27 | partitions_into | out:N | U[out] |
| 28 | distinct_partitions_into | out:N | U[out] |
| 29 | primes_into | out:N | U[out] |
| 30 | is_prime | n:U | boolean |
| 31 | next_prime | n:U | U |
| 32 | prev_prime | n:U | U |
| 33 | nth_prime | n:N | U |
| 34 | binomial_transform | a:I[], out:N | I[out] |
| 35 | inverse_binomial_transform | a:I[], out:N | I[out] |
| 36 | mobius_transform | a:I[], out:N | I[out] |
| 37 | inverse_mobius_transform | a:I[], out:N | I[out] |
| 38 | motzkin | n:N | U |
| 39 | motzkin_u128 | n:N | U128 |
| 40 | schroeder_large | n:N | U |
| 41 | schroeder_large_u128 | n:N | U128 |
| 42 | schroeder_small | n:N | U |
| 43 | schroeder_small_u128 | n:N | U128 |
| 44 | zigzag | n:N, work:N | U |
| 45 | zigzag_u128 | n:N, work:N | U128 |
| 46 | zigzag_work_len | n:N | U |
| 47 | bernoulli | n:N, work:N | numerator I128, denominator U128 |
| 48 | genocchi | n:N, work:N | I128 |
| 49 | prime_count_work_len | x:U | U |
| 50 | prime_count | x:U, work:N | U |

The functions 38 to 50 are the Motzkin, Schröder, zigzag, Bernoulli and Genocchi numbers and the
count of primes. All values are exact whole numbers with no unit. `work` is an element count: the
wrapper makes the work buffer, and `zigzagWorkLen` and `primeCountWorkLen` give the size. A result
that does not fit gives status `overflow`; a short `work` gives `invalid_input` with input `work`.
The wrapper returns `bernoulli` as `{ numerator, denominator }` (reduced, denominator positive).
Example: `m.f64.motzkin(5)` gives `21n`. `bernoulli` and `genocchi` work to n = 38. The tests are
`wasm/tests/named.mjs` (the reference file of `tests/generated/named_numbers.tsv`, one invalid input).

## JavaScript wrapper

`wasm/js/sequences.js` is an ES module for Node 22 and browsers. Its only runtime
exports are frozen `STATUS`, `SequencesError`, and async `load(source)`. The package
has hand-written declarations in `wasm/js/sequences.d.ts`; it has no npm
dependency, no module imports, and no wasm-bindgen.

The folder `wasm/js/` is the npm package `@ricemath/sequences`
(`npm install @ricemath/sequences`). `wasm/build-npm.sh` builds the module and copies it
to `wasm/js/sequences.wasm` with the licence files (all git-ignored);
`node --test wasm/tests/package.mjs` packs, installs and loads the tarball. The
workflow `.github/workflows/npm.yml` publishes it on a tag `npm-v*` with npm trusted
publishing (OIDC), without a token secret.

`load()` with no argument loads `sequences.wasm` next to `sequences.js`: in Node it
reads the file, in a browser it fetches the URL. `load` also accepts an `ArrayBuffer`, a typed-array view (including a subview), a
`DataView`, or a compiled `WebAssembly.Module`. It instantiates without imports and
returns exactly `{ version, exports, functionNames, f64 }`. `exports` gives the raw
module exports. Function numbers are looked up in the module's `functionNames`.
Each load creates an independent instance. All calls after loading are synchronous.

`f64.call(coreName, args)` and the members below use the same metadata table.
Arguments follow the ABI table above: `U`, `I`, and `H` are `bigint`; `N` is a
nonnegative integer `number` fitting u32. Lists are arrays of `bigint`. `out` and
`work` are lengths, not caller buffers. Results are exact `bigint`, numeric counts
or mobius signs, booleans, frozen arrays, or `null` for absent membership/recurrences.
Wide values are copied as bits, including NaN bit patterns. The `f64` name describes
the ABI slot storage. The wrapper only marshals values; the module computes them.
Memory views are refreshed after export calls that can grow memory, and results
are copied before another call can overwrite them.

| Member | Core function | Arguments in order |
|---|---|---|
| `totient` | `totient` | `n` |
| `mobius` | `mobius` | `n` |
| `divisorCount` | `divisor_count` | `n` |
| `divisorSigma` | `divisor_sigma` | `k, n` |
| `omega` | `omega` | `n` |
| `bigOmega` | `big_omega` | `n` |
| `binomial` | `binomial` | `n, k` |
| `catalan` | `catalan` | `n` |
| `bell` | `bell` | `n` |
| `stirling2` | `stirling2` | `n, k` |
| `stirling1` | `stirling1` | `n, k` |
| `berlekampMassey` | `berlekamp_massey` | `seq, p, out, work` |
| `factorial` | `factorial` | `n` |
| `doubleFactorial` | `double_factorial` | `n` |
| `subfactorial` | `subfactorial` | `n` |
| `polygonal` | `polygonal` | `s, n` |
| `pyramidal` | `pyramidal` | `s, n` |
| `polygonalIndex` | `polygonal_index` | `s, x` |
| `eulerTransform` | `euler_transform` | `a, out, work` |
| `inverseEulerTransform` | `inverse_euler_transform` | `b, out, work` |
| `fibonacci` | `fibonacci` | `n` |
| `lucas` | `lucas` | `n` |
| `fibonacciInto` | `fibonacci_into` | `out` |
| `fibonacciIndex` | `fibonacci_index` | `x` |
| `guessLinearRecurrence` | `guess_linear_recurrence` | `seq, out, work` |
| `linearRecurrenceNth` | `linear_recurrence_nth` | `coeffs, init, n, work` |
| `linearRecurrenceNthMod` | `linear_recurrence_nth_mod` | `coeffs, init, n, p, work` |
| `partitionsInto` | `partitions_into` | `out` |
| `distinctPartitionsInto` | `distinct_partitions_into` | `out` |
| `primesInto` | `primes_into` | `out` |
| `isPrime` | `is_prime` | `n` |
| `nextPrime` | `next_prime` | `n` |
| `prevPrime` | `prev_prime` | `n` |
| `nthPrime` | `nth_prime` | `n` |
| `binomialTransform` | `binomial_transform` | `a, out` |
| `inverseBinomialTransform` | `inverse_binomial_transform` | `a, out` |
| `mobiusTransform` | `mobius_transform` | `a, out` |
| `inverseMobiusTransform` | `inverse_mobius_transform` | `a, out` |

`SequencesError extends Error` has `status` (the full positioned C code), `code`
(the C kind name), `input` (the detail field), and `reason`. Its `detail` is a frozen
copy with the Rust `RmSequencesErrorDetail` field names, including `expected_value`
and `found_value`; integer fields are `bigint`. Unknown core names throw
`status: 100`, `code: "bad_call"` before invoking any module export. Invalid wrapper
argument types/ranges/counts also throw status 100, with `detail: null`. Core errors
retain the C parameter positions and detail; the wrapper does not retry calls.

In a browser, pass bytes supplied by the application to `load`; the wrapper does
not fetch a module. The returned `functionNames` lists core names for `call`, while
`Functions` declares exactly `call` and the 51 camelCase members above.

## Example

[The Node example](../wasm/js/example.mjs) calls five different modules and
prints one invalid-input error with its full status and detail. Every result
comes from the module. The gate runs this program and compares its output
with the following captured block; an empty block also fails.

<!-- expected output of wasm/js/example.mjs -->
```text
fibonacci(10) = 55
binomial(10, 3) = 120
factorial(6) = 720
totient(36) = 12
nextPrime(100) = 101
totient(0): status=257 code=invalid_input input=n reason=must be positive
```
