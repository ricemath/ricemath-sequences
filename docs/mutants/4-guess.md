Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| src/guess.rs line 123 (guess_linear_recurrence), `P1 % P2` | `%` to `+` | `pow_mod` first computes `b % m` with `m = P2`, and `P1 + P2` (about 2^61) fits `u64`, so `pow_mod(P1 + P2, ..)` and `pow_mod(P1 % P2, ..)` return the same value. |
