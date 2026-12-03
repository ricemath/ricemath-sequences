# Changelog

## Unreleased

- `python/`: ctypes package for all 38 sequence functions, exact fixture replay, thread tests and a checked example in `docs/python.md`.
- `wasm/`: WebAssembly module for 38 sequence functions, private JavaScript wrapper, types, fixture replay and a checked Node example in `docs/wasm.md`.
- `capi/`: C ABI for 38 sequence functions and 3 helpers, with tests, documentation and a checked static/shared example.

## 0.1.0 (not yet published)

- Repository seeded (gate with lint standard v1, rules, licences).
- Shared API: `Error` with the input helpers, the sealed output trait `Uint` (`u64`, `u128`), and the
  crate-internal integer helpers (`gcd`, `isqrt`, `mul_mod`, `pow_mod`, `checked_mul_div`, a
  deterministic primality test and a Pollard-rho factorization for `u64`) with unit tests.
- `fibonacci`, `lucas`, `fibonacci_into` and `fibonacci_index` with the replay of every fixture row
  (`u64` and `u128`) and property tests.
- Specs for the other 34 functions; an exact fixture for all 38 functions made from
  the definitions by two routes and checked against sympy; fixture and spec checks in the gate.
- The 38 functions of release 0.1:
  - `fibonacci`: `fibonacci`, `lucas`, `fibonacci_into`, `fibonacci_index`.
  - `combinatorial`: `binomial`, `catalan`, `bell`, `stirling2`, `stirling1`.
  - `elementary`: `factorial`, `double_factorial`, `subfactorial`, `polygonal`, `pyramidal`, `polygonal_index`.
  - `partitions`: `partitions_into`, `distinct_partitions_into`.
  - `primes`: `is_prime`, `next_prime`, `prev_prime`, `primes_into`, `nth_prime`.
  - `arithmetic`: `totient`, `mobius`, `divisor_count`, `divisor_sigma`, `omega`, `big_omega`.
  - `transform`: `binomial_transform`, `inverse_binomial_transform`, `mobius_transform`, `inverse_mobius_transform`.
  - `euler_transform`: `euler_transform`, `inverse_euler_transform`.
  - `berlekamp_massey`: `berlekamp_massey`.
  - `linear_recurrence`: `linear_recurrence_nth`, `linear_recurrence_nth_mod`.
  - `guess`: `guess_linear_recurrence`.
- Every function is re-exported at the crate root.
- Validation report: `examples/validation_report.rs` writes the fixture counts per function to
  `docs/validation-report.json`; the gate compares the two.
