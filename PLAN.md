# PLAN: ricemath-sequences

Status 2026-12-01: all rows of release 0.1 are done; the owner publishes
(`docs/release-checklist-0.1.md`). Nothing is published. The rows below were drafted for the SkyBuild
project of this repository; a row key is written here by its tail (the service adds the project
prefix `SEQ-`). Plan source: the owner's `ricemathplan` directory (domains/disc-discrete-esoteric.md
row DISC-1; 04-licensing-and-provenance.md; 14-citations-and-validation.md;
29-lint-standard-and-refactory.md).

## Scope of release 0.1: a first slice of plan row DISC-1

Plan row DISC-1: named integer sequences with OEIS A-numbers (generators, nth term, membership),
transforms (binomial, Euler, Moebius, inverse), and sequence guessing (linear recurrences by
Berlekamp-Massey; holonomic guessing basic). Release 0.1 takes 38 functions in 11 modules:

- `fibonacci` (seed): `fibonacci`, `lucas`, `fibonacci_into` (a prefix), `fibonacci_index`
  (membership).
- `combinatorial`: `binomial`, `catalan`, `bell`, `stirling2`, `stirling1` (unsigned).
- `elementary`: `factorial`, `double_factorial`, `subfactorial`, `polygonal`, `pyramidal`,
  `polygonal_index` (membership).
- `partitions`: `partitions_into`, `distinct_partitions_into` (prefixes).
- `primes`: `is_prime`, `next_prime`, `prev_prime`, `primes_into`, `nth_prime`.
- `arithmetic`: `totient`, `mobius`, `divisor_count`, `divisor_sigma`, `omega`, `big_omega`.
- `transform`: `binomial_transform`, `inverse_binomial_transform`, `mobius_transform`,
  `inverse_mobius_transform`.
- `euler_transform`: `euler_transform`, `inverse_euler_transform`.
- `berlekamp_massey`: `berlekamp_massey` over GF(p).
- `linear_recurrence`: `linear_recurrence_nth` (exact i128), `linear_recurrence_nth_mod`.
- `guess`: `guess_linear_recurrence` (an integer linear recurrence from the first terms).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; `no_std` with the default
feature `std`; no allocation; no unsafe code; `publish = false` until the owner publishes; lint
standard v1 from the first commit.

### Why this crate is still worth it (plan note "uses math-prime-util", and the overlap with existing sequence crates)

1. no_std and no allocation: every function runs on a microcontroller (the gate builds for
   `thumbv7em-none-eabihf`); sequences are filled into caller slices.
2. Exact `u64`/`u128` results with a typed `Overflow` (no silent wrap), one rule for every function.
3. Fixtures from the definitions by two exact routes plus sympy: provenance without OEIS data.
4. Transforms, Berlekamp-Massey and the recurrence guess in one small crate with stated overflow rules.
5. A base for the bindings (C ABI, wasm, Python) of the catalog; primes stay small here, `math-prime-util` stays the large engine.

### Cuts of this slice (2026-12-01), each a decision the owner can change

1. **No bigint** (plan deferred decision D1). Results are `u64`, `u128` or `i128`; a larger value is
   `Error::Overflow`. A later release can add a bigint feature after D1.
2. **No dependency on `math-prime-util`** (the plan row says "uses math-prime-util"): a private git
   dependency cannot be fetched by the offline gate, and the owner rule is no dependency without
   approval. `src/arith.rs` holds a deterministic Miller-Rabin test and a Pollard-rho factorization
   for `u64`. Prime counting and the n-th prime at large n are later work, with `math-prime-util`.
3. **No OEIS data at all**, also not as test data (stricter than plan row R4-8, which allowed b-files
   in test data with attribution): every value is computed from the definition by two routes.
   A-numbers are references only, named from memory (not checked: no network).
4. **Guessing is linear recurrences with integer coefficients only.** Holonomic (P-recursive)
   guessing needs exact rational linear algebra over big numbers (D1): later.
5. The generic functions take `T: Uint` (`u64` or `u128`); the number theory functions take `u64`;
   the transforms and recurrences take `i128` (they need signs).
6. `stirling1`/`stirling2` take `n <= 65_535`; the binomial transforms take at most 128 terms (every
   `C(n, k)` with `n <= 127` fits `i128`).
7. Later, not in 0.1: bigint results; holonomic guessing; prime counting (`pi(x)`) and the n-th prime
   at scale; more named families (Motzkin, Schroeder, Euler zigzag, Bernoulli numerators, Genocchi);
   the Python package, the C ABI and other languages, the calculator pages; the platform matrix.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Uint` for `u64` and `u128` (`from_u128`, `to_u128`, `MAX_U128`, `BITS`). Every generic function computes in `u128` with checked operations and converts the result with `crate::uint::fit`; so `u64` and `u128` give the same value wherever both hold it, and `Error::Overflow` above the type. |
| C2 | Every public function is a free function in one public module per row. Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` (outside the domain or a buffer too short; checked first, in the order that the stub doc gives), `Overflow { reason }` (the result, or a stated intermediate value, does not fit), `NoValue { reason }` (no value exists, for example `prev_prime(2)`). Helpers: `crate::error::{invalid, overflow, no_value, check_len}`. |
| C4 | No allocation: a function that makes a sequence fills `out: &mut [T]`; a function that needs scratch space takes `work: &mut [...]` with a stated length. A buffer argument of the fixture is written as its length. |
| C5 | Overflow rule. Where the stub doc says "no spurious overflow", every intermediate value is at most the result (stated for each method), so `Overflow` means the exact result does not fit. Where a method has intermediate values above the result (the signed transforms, the exact recurrence, the check of the guess), the stub doc names each checked step and its order, and `Overflow` follows that rule; the fixture holds a row where the rule gives `Overflow` and the exact value would fit. |
| C6 | Crate-internal helpers (`src/arith.rs`, seed, tested): `gcd`, `isqrt`, `mul_mod`, `pow_mod`, `checked_mul_div` (an exact `a b / c` through a gcd reduction), `is_prime` (trial division by the primes below 50, then the strong probable-prime test to the 12 prime bases 2 to 37, deterministic below 2^64), `factor` (trial division below 1000, then Brent's form of Pollard's rho; at most 15 distinct primes in a fixed array). An unnamed constant keeps the helpers live before a row calls them (no dead code, no lint exception). |
| C7 | Prefix fills (`*_into`) give `Ok(())` for an empty slice and `Overflow` when a term does not fit `T` (the slice content is then not specified). Membership functions return `Option` (`None` when the value is not in the sequence). |
| C8 | Recurrences: Massey's algorithm over GF(p) for a prime `p < 2^64` (products through `u128`); the n-th term mod p by Fiduccia's method (`x^n` mod the characteristic polynomial); the guess runs Massey mod `2^61 - 1` and mod `2^31 - 1`, lifts each coefficient by the CRT to a symmetric integer and checks every term exactly in `i128`. It accepts only `2 L <= len`. |
| C9 | Accuracy: none to state. Every result is exact or an error; every check is an equality. |

## Fixture format (changed from the float crates of the catalog)

The float crates hold `o` (an mpmath value), a bound `k eps scale` and a twin file for `f32`. This
crate holds exact integers, so:

- One file `tests/fixtures/values.tsv`, columns `function`, `args`, `error`, `o`, `x`. Arguments and
  outputs are separated by `;`, a list is `[a,b,...]`, `none` is `Option::None`, `true`/`false` a
  `bool`, and a buffer argument is its length. There is no tolerance column.
- One file serves `u64` and `u128`: `o` holds the exact value; the `u64` replay expects
  `Error::Overflow` where an integer of `o` is above `u64::MAX` (the type rule of
  `tests/common/mod.rs`). `error = Overflow` marks a value above `u128` (or `i128`), or a row where the
  overflow rule of C5 stops the method.
- The check is an equality of the text of the result (`Out` in `tests/common/mod.rs`) with `o`, and
  with `x` where sympy has the function.

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the algorithms are the
definitions, recurrences and generating functions as the textbooks give them, Massey's algorithm,
Fiduccia's method, the Miller-Rabin test and Pollard's rho method. Each spec cites them with
`read: none` and no locator. No OEIS data or text was read or copied.

| Route | What | Where |
|---|---|---|
| O | The definition in exact Python integers (a recurrence, a sum, a sieve, a product formula from the factorization); for the rule-overflow functions route O follows the stated rule | `tools/oracle/formulas.py`, the `o` column |
| S | A second exact route with another method: fast doubling (Fibonacci), the explicit sum or the band (Stirling), the Bell triangle, the pentagonal recurrence (partitions), Euler's odd-parts identity (distinct partitions), sympy `factorint`/`isprime` (primes), divisor enumeration (sigma), the generating function and the forward differences (transforms), the power series product (Euler transform), Gauss over GF(p) (Berlekamp-Massey), the companion matrix power (recurrences), the method of the crate in Python against the rational Berlekamp-Massey (guess). The generator stops when O and S differ, except a stated rule overflow (listed by the generator) | the generator only |
| X | sympy 1.14.0 where it has the function (fibonacci, lucas, binomial, catalan, bell, stirling, factorial, factorial2, subfactorial, partition, isprime, totient, mobius, divisor_count, divisor_sigma, linrec, find_linear_recurrence) | the `x` column |
| P | Properties in each test file (identities, inverse pairs, `u64` against `u128`, prefix against single terms, membership against the term) | the test files |

Hard cases in the fixture: the last term in `u64` and in `u128` and the first term past each
(`F(93)`, `F(186)`, `p(416)`, `p(1458)`, `q(791)`, `q(2821)`, `20!`, `34!`); `binomial` at
`n = 2^64 - 1` and at `C(130, 65)`, `C(131, 65)`; Stirling rows with `n - k` at the
band limits (127, 128 for `S2`; 34, 35 for `c`) and `n = 65_535`, `65_536`; the largest prime below
`2^64` (`next_prime` overflow), `prev_prime(2)` (no value), strong pseudoprimes to small bases
(3215031751, 3825123056546413051), `(2^32 - 5)^2`; factorizations with 15 distinct primes and with
two 31-bit primes; transforms of 128 and 129 terms and of values near `2^126`; the rule overflow of
the inverse binomial transform, of the exact recurrence (`2 (2^126 + 1)`) and of the guess
(`2^126 + i`); `linear_recurrence_nth_mod` at `n = 2^64 - 1`; sequences without an integer
recurrence (the primes, a halving sequence) and with an accidental one (`10` factorials: `L = 5`).

## Fixture rule for the rows

The rows of 0.1 may NOT change the fixture, the generator or `tests/common/`. If a row cannot match a
fixture row with the method of the stub doc, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (arguments), the expected and the found result, and
the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, helpers, `fibonacci` module, oracle, fixture, stubs, specs, gate | - |
| COMBINATORIAL-NUMBERS | `combinatorial`: `binomial`, `catalan`, `bell`, `stirling2`, `stirling1` | - |
| FACTORIALS-AND-FIGURATE-NUMBERS | `elementary`: factorials, derangements, polygonal and pyramidal numbers | - |
| PARTITION-NUMBERS | `partitions`: `partitions_into`, `distinct_partitions_into` | - |
| PRIMES | `primes`: `is_prime`, `next_prime`, `prev_prime`, `primes_into`, `nth_prime` | - |
| MULTIPLICATIVE-FUNCTIONS | `arithmetic`: `totient`, `mobius`, `divisor_count`, `divisor_sigma`, `omega`, `big_omega` | - |
| BINOMIAL-AND-MOBIUS-TRANSFORMS | `transform`: the four transforms | - |
| EULER-TRANSFORM | `euler_transform`: `euler_transform`, `inverse_euler_transform` | - |
| BERLEKAMP-MASSEY | `berlekamp_massey`: `berlekamp_massey` | - |
| LINEAR-RECURRENCE-TERMS | `linear_recurrence`: `linear_recurrence_nth`, `linear_recurrence_nth_mod` | - |
| GUESS-LINEAR-RECURRENCE | `guess`: `guess_linear_recurrence` | BERLEKAMP-MASSEY |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -8 | C library for 38 sequence functions and 3 helpers, generated header, tests and `docs/c-api.md` with a checked example | release 0.1 rows |
| WASM-1 to -4 | WebAssembly module for 38 sequence functions, private JavaScript wrapper, types, fixture replay and `docs/wasm.md` with a checked Node example | C-LIBRARY-1 to -8 |
| PYTHON-1 to -4 | Standard-library ctypes package for 38 sequence functions, errors, exact fixture replay, thread tests and `docs/python.md` with a checked example | C-LIBRARY-1 to -8 |

Each function row edits only its own module file and spec file and creates its own test file, so
the nine rows without a dependency run in parallel without conflicts.

## Validation summary

Counts of `docs/validation-report.json`, per function and output type.

| Function | Type | Rows | Error rows | Type-overflow rows | Route X rows |
|---|---|---|---|---|---|
| `totient` | u64 | 114 | 1 | 0 | 113 |
| `mobius` | i8 | 114 | 1 | 0 | 113 |
| `divisor_count` | u64 | 114 | 1 | 0 | 113 |
| `divisor_sigma` | u64 | 220 | 31 | 15 | 174 |
| `divisor_sigma` | u128 | 220 | 31 | 0 | 189 |
| `omega` | u32 | 114 | 1 | 0 | 0 |
| `big_omega` | u32 | 114 | 1 | 0 | 0 |
| `berlekamp_massey` | u64 | 13 | 4 | 0 | 0 |
| `binomial` | u64 | 127 | 2 | 11 | 114 |
| `binomial` | u128 | 127 | 2 | 0 | 125 |
| `catalan` | u64 | 83 | 13 | 33 | 37 |
| `catalan` | u128 | 83 | 13 | 0 | 70 |
| `bell` | u64 | 63 | 20 | 17 | 26 |
| `bell` | u128 | 63 | 20 | 0 | 43 |
| `stirling2` | u64 | 128 | 6 | 5 | 112 |
| `stirling2` | u128 | 128 | 6 | 0 | 117 |
| `stirling1` | u64 | 128 | 12 | 4 | 108 |
| `stirling1` | u128 | 128 | 12 | 0 | 112 |
| `factorial` | u64 | 43 | 8 | 14 | 21 |
| `factorial` | u128 | 43 | 8 | 0 | 35 |
| `double_factorial` | u64 | 73 | 16 | 23 | 34 |
| `double_factorial` | u128 | 73 | 16 | 0 | 57 |
| `subfactorial` | u64 | 43 | 8 | 14 | 21 |
| `subfactorial` | u128 | 43 | 8 | 0 | 35 |
| `polygonal` | u64 | 110 | 38 | 29 | 0 |
| `polygonal` | u128 | 110 | 38 | 0 | 0 |
| `pyramidal` | u64 | 110 | 41 | 29 | 0 |
| `pyramidal` | u128 | 110 | 41 | 0 | 0 |
| `polygonal_index` | u64 | 141 | 12 | 0 | 0 |
| `euler_transform` | i128 | 11 | 2 | 0 | 0 |
| `inverse_euler_transform` | i128 | 10 | 4 | 0 | 0 |
| `fibonacci` | u64 | 203 | 16 | 93 | 94 |
| `fibonacci` | u128 | 203 | 16 | 0 | 187 |
| `lucas` | u64 | 203 | 18 | 92 | 93 |
| `lucas` | u128 | 203 | 18 | 0 | 185 |
| `fibonacci_into` | u64 | 10 | 1 | 3 | 6 |
| `fibonacci_into` | u128 | 10 | 1 | 0 | 9 |
| `fibonacci_index` | u32 | 43 | 0 | 0 | 0 |
| `guess_linear_recurrence` | i128 | 17 | 3 | 0 | 12 |
| `linear_recurrence_nth` | i128 | 19 | 5 | 0 | 12 |
| `linear_recurrence_nth_mod` | u64 | 13 | 4 | 0 | 0 |
| `partitions_into` | u64 | 9 | 1 | 2 | 6 |
| `partitions_into` | u128 | 9 | 1 | 0 | 8 |
| `distinct_partitions_into` | u64 | 9 | 1 | 2 | 0 |
| `distinct_partitions_into` | u128 | 9 | 1 | 0 | 0 |
| `is_prime` | bool | 215 | 0 | 0 | 215 |
| `next_prime` | u64 | 11 | 2 | 0 | 0 |
| `prev_prime` | u64 | 9 | 3 | 0 | 0 |
| `primes_into` | u64 | 4 | 0 | 0 | 0 |
| `nth_prime` | u64 | 8 | 1 | 0 | 0 |
| `binomial_transform` | i128 | 13 | 5 | 0 | 0 |
| `inverse_binomial_transform` | i128 | 13 | 3 | 0 | 0 |
| `mobius_transform` | i128 | 13 | 1 | 0 | 0 |
| `inverse_mobius_transform` | i128 | 13 | 2 | 0 | 0 |

## Not measured or not done in the seed

- The OEIS A-numbers are named from memory and not checked against the OEIS (no network).
- sympy's `lfsr_connection_polynomial` stalled on some rows: Berlekamp-Massey has no route X
  (route S, Gauss over GF(p), checks it). The transforms and the figurate numbers have no route X
  (no independent package); route S checks them.
- The generator takes about 10 seconds on the system Python of the seed machine.
- No speed measurement. `nth_prime` walks the numbers with the primality test (about n ln n tests).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
