# Factors of an integer, prime test to 128 bits, radical and abc quality (Rust)

Module `factor`, re-exported at the crate root. Later tasks for the other languages read this page.

## Signatures

```text
pub fn is_prime_u128(n: u128) -> PrimeTest            // Composite | Prime | ProbablePrime
pub fn factor(n: u64, out: &mut [(u64, u32)]) -> Result<usize, Error>
pub fn factor_u128(n: u128, max_steps: u64, out: &mut [(u128, u32)]) -> Result<Factored, Error>
pub struct Factored { pub count: usize, pub rest: u128 }
pub fn radical(n: u64) -> Result<u64, Error>
pub fn abc_quality(a: u64, b: u64, c: u64) -> Result<f64, Error>
```

## Measured accuracy

| Function | Result type | Measured accuracy |
|---|---|---|
| `is_prime_u128` | enum | Exact below 2^64. Above: `Composite` is exact; `ProbablePrime` is the Baillie-PSW answer (no known counterexample, no proof). Tests: 2^127 - 1 passes; strong pseudoprimes to base 2 above 2^64 of the form p (2p - 1) are `Composite`; every `u64` near `u64::MAX` agrees with `is_prime`. |
| `factor` | exact | Exact; the product of the pairs is n in 300 pseudo-random cases; `u64::MAX` = 3 * 5 * 17 * 257 * 641 * 65537 * 6700417. |
| `factor_u128` | exact | Exact for the parts it splits; `rest` holds the unsplit part. Factors above 2^64 are probable primes. |
| `radical` | exact | Exact. |
| `abc_quality` | `f64` | 2 + 3^10 * 109 = 23^5 gives 1.62991168413 within 1e-10 (a few ulp; the logarithm is a series of the atanh form written for this crate, because the crate has no libm). |

Method: trial division by small primes, rho method of Pollard with the cycle search of Brent
(`x -> x^2 + c`, start value 2, `c = 1, 2, ...`), Baillie-PSW above 2^64. Products modulo a
`u128` are exact double-and-add steps (no wrap). `factor` calls the crate-internal factoring of
`u64`; the new function adds the public form and the error rules.

## Sources (all `read: via` this task text; no source text was opened)

- R. Crandall and C. Pomerance, Prime Numbers: A Computational Perspective, 2005 (`read: none`).
- R. Baillie and S. Wagstaff, Lucas Pseudoprimes, Math. Comp. 35, 1980 (`read: none`).
- R. P. Brent, An improved Monte Carlo factorization algorithm, BIT 20, 1980 (`read: none`).

The Meissel-Lehmer formula and the Selfridge parameters are used as the task text states them
(`read: via` the task SEQ-FACTOR-AND-WIDE-PRIME-FUNCTIONS-RS).

## Left out, with the reason

- `prime_count_large`: the present `prime_count` costs about x^(3/4), not x, and takes work
  memory of about 2 sqrt(x) entries; it gives pi(10^12) = 37607912018 in under 40 seconds in a
  debug build. A Meissel-Lehmer version was not needed.
- `_u`, `_propagate` and `_f32` versions: the inputs are exact integers and have no
  uncertainty; `abc_quality` has no useful first-order rule for an integer input.
- A fixture file and a spec with oracle rows (`tools/oracle/`): the tests compare with exact
  independent integer code in the test file and with the check values of the task text. A
  generator for the pseudoprimes and a `spec/factor.yaml` are later work.
- Languages: the C library (`capi/`, page `docs/c-api.md`) has all five functions now, in double only (no `float` form exists in Rust): `rm_sequences_is_prime_u128` (0 composite, 1 prime, 2 probable prime), `rm_sequences_factor`, `rm_sequences_factor_u128`, `rm_sequences_radical`, `rm_sequences_abc_quality`. Python (ctypes and pyo3, page `python/README.md`) has all five. MATLAB and Octave have `is_prime_u128`, `radical` and `abc_quality`; `factor` and `factor_u128` need caller buffers that the MATLAB gateway cannot size, so the page names them as not offered. C#, Java, Perl, R, Fortran, COBOL and the XLL do not have them yet: later tasks (their coverage tests list the five names as exceptions).

## Languages that have the functions now

- Rust (this page) and Go (`go/factor.go`: `IsPrimeU128`, `Factor`, `FactorU128`, `Radical`,
  `AbcQuality`; the 128-bit parts use `math/big`).
- Ada (`Ricemath_Sequences.Factorization`).
- The C library (`capi/`), Python, and MATLAB and Octave (three functions): see the line above.
- WebAssembly and JavaScript, and Excel: not yet. The C library now has the five functions, but these
  pages do not offer them yet; their pages say so with the reason.
