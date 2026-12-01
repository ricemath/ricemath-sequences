# Changelog

## Unreleased

- Repository seeded (gate with lint standard v1, rules, licences).
- Shared API: `Error` with the input helpers, the sealed output trait `Uint` (`u64`, `u128`), and the
  crate-internal integer helpers (`gcd`, `isqrt`, `mul_mod`, `pow_mod`, `checked_mul_div`, a
  deterministic primality test and a Pollard-rho factorization for `u64`) with unit tests.
- `fibonacci`, `lucas`, `fibonacci_into` and `fibonacci_index` with the replay of every fixture row
  (`u64` and `u128`) and property tests.
- Stub modules and specs for the other 34 functions; an exact fixture for all 38 functions made from
  the definitions by two routes and checked against sympy; fixture and spec checks in the gate.
