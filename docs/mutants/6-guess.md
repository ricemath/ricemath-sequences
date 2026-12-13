Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| src/guess.rs line 123 (guess_linear_recurrence), col 30 | `%` to `+` | `pow_mod` (src/arith.rs line 57) first sets `base = b % m`, and `(P1 + P2) % P2 == P1 % P2`, so the inverse is the same; the sum is below 2^62 and does not overflow `u64`. |
