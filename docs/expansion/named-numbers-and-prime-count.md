# Named numbers and the prime count (Rust)

These functions are new in the Rust crate. They are public in `ricemath_sequences::combinatorial`
and `ricemath_sequences::primes`. They are not re-exported at the crate root: a root re-export
would add them to every language page, and those pages are the work of the next tasks.

## Signatures

```rust
// ricemath_sequences::combinatorial
pub fn motzkin<T: Uint>(n: u32) -> Result<T, Error>
pub fn schroeder_large<T: Uint>(n: u32) -> Result<T, Error>
pub fn schroeder_small<T: Uint>(n: u32) -> Result<T, Error>
pub fn zigzag_work_len(n: u32) -> usize                       // 2 (n + 1) entries
pub fn zigzag<T: Uint>(n: u32, work: &mut [u128]) -> Result<T, Error>
pub fn bernoulli(n: u32, work: &mut [u128]) -> Result<(i128, u128), Error>  // (numerator, denominator)
pub fn genocchi(n: u32, work: &mut [u128]) -> Result<i128, Error>

// ricemath_sequences::primes
pub fn prime_count_work_len(x: u64) -> usize                  // 2 (floor(sqrt(x)) + 1) entries
pub fn prime_count(x: u64, work: &mut [u64]) -> Result<u64, Error>
```

`T` is `u64` or `u128`. A result that does not fit is `Error::Overflow`. A `work` slice that is too
short is `Error::InvalidInput` named `work`. No function allocates.

## Measured range and accuracy

`tests/named_numbers.rs` compares every index from 0 to 129 with an exact reference and checks that
an index whose value does not fit gives `Error::Overflow`. The reference file is
`tests/generated/named_numbers.tsv`, made by `tools/oracle/gen_named_numbers.py` with exact integers
and fractions (it shares no code with the crate). For `zigzag` the largest index is 24 in `u64` and
38 in `u128`. `bernoulli` and `genocchi` work to n = 38 (even n; odd n are trivial). `prime_count`
agrees with the reference at 20 points up to 10^10, with `is_prime` for x up to 10^6, and
`prime_count(nth_prime(n)) = n`. Every result is exact: there is no tolerance.

## Left out, with the reason

- Float, `_u` (uncertainty), `_propagate` and `_f32` versions: the crate is integer-only (PLAN.md,
  C9). These functions return exact integers, so a first-order uncertainty rule does not apply.
- `bernoulli` and `genocchi` above n = 38: the whole-number link needs `n * zigzag(n-1)` in `u128`.
  A wide-integer version is later work.
- Crate-root re-exports and the language folders other than C and MATLAB: the next tasks add them.

## Languages that have the functions now

- C (`capi/include/ricemath_sequences.h`): all of them. `motzkin`, `schroeder_large`, `schroeder_small`
  and `zigzag` have a `u64` form and a `_u128` form. `bernoulli` gives a numerator (`i128`) and a
  denominator (`u128`). `zigzag_work_len` and `prime_count_work_len` give the work size. The work
  buffers are caller memory. Tests: `capi/tests/named_numbers.rs` (reference file, one invalid input)
  and the examples of `docs/c-api.md`.
- MATLAB and Octave (`matlab/generated`): `motzkin`, `schroeder_large`, `schroeder_small` (also
  `_u128`), `zigzag_work_len` and `prime_count_work_len`. `zigzag`, `bernoulli`, `genocchi` and
  `prime_count` need a wide work buffer, which the gateway has no form for: not offered.
- Go (`go/named_numbers.go`, `go/primes.go`): all of them, as a native port. `Bernoulli` gives a
  `Fraction` struct. Tests: `go/named_numbers_test.go`. Page: `docs/go.md`.
- Ada (`ricemath_sequences-named_numbers`, `-primes`): all of them, as a native port. Results are
  records (`Count_Result`, `Fraction_Result`, `Signed_Result`, `Prime_Result`). Tests:
  `ada/tests/src/named_tests.adb`. Page: `docs/ada.md`.
- WebAssembly and JavaScript (`wasm/`): all of them (function numbers 38 to 50; `bernoulli` gives
  `{ numerator, denominator }`). Tests: `wasm/tests/named.mjs`. Page: `docs/wasm.md`.
- Excel add-in (`excel/`): see `docs/excel.md` for the functions and the reason for any left out.
  Tests: `excel/tests/named.test.ts`.
- R (`r/R/sequences.R`, C layer `r/src/ricemath.c`): `motzkin`, `schroeder_large`, `schroeder_small`,
  `zigzag` (argument `wide`), `bernoulli` (text `numerator/denominator`) and `genocchi`. Tests:
  `r/tests/testthat/test-named-numbers.R`.
- Perl (`Math::RiceMath::Sequences::NamedNumbers`): the same six, as a native port. Tests:
  `perl/t/18-named_numbers.t`, `perl/t/23-coverage.t`. Page: `docs/perl.md`.
- Java (`Sequences`): the same six, each with a `U128` form, and `zigzagWorkLen`; `bernoulli` gives a
  `Fraction`. Tests: `java/src/test/java/com/ricemath/sequences/NamedTest.java`.
- `prime_count` is not in R, Perl or Java yet: the work buffer grows with sqrt(x).
- C#, Python, Fortran, COBOL and the Excel XLL: not yet.
