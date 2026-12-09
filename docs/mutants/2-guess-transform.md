14 mutants not caught before this row, 3 killed by this row, 11 listed as equivalent.

Killed by `tests/mutants_2_guess_transform.rs`: the three mutants of `lift` in `src/guess.rs` (`-` to `+`, `-` to `/`, `-` to `/`).

| Location | Mutation | Why it is equal |
|---|---|---|
| src/berlekamp_massey.rs `berlekamp_massey` `split_at_mut(size + 1)` | `+` to `*` | The last cell of `previous` is read only at index `size`, and the index `(j + 1) - shift` is at most `size - 1`, so the shorter slice is never read there. |
| src/combinatorial.rs `catalan` `n > 1000` | `>` to `==` | `catalan` for n above 1000 overflows `u128` in the loop long before n = 70 steps end, so the same `Error::Overflow` comes back. |
| src/combinatorial.rs `catalan` `n > 1000` | `>` to `>=` | `catalan(1000)` does not fit `u128`, so the loop returns the same `Error::Overflow` as the guard. |
| src/elementary.rs `double_factorial` `2 - n % 2` | `-` to `+` | For odd n the range starts at 3 instead of 1, and the factor 1 does not change the product (n = 1 gives an empty range and the product 1). |
| src/fibonacci.rs `fibonacci_index` `a > x` | `>` to `==` | `a == x` returns before this test, so the test never holds; the loop ends at the overflow branch, which returns `None` for any `x` that is not a term. |
| src/fibonacci.rs `fibonacci_index` `a > x` | `>` to `>=` | `a == x` returns before this test, so `>=` and `>` give the same result. |
| src/guess.rs `guess_linear_recurrence` `P1 % P2` | `%` to `+` | `pow_mod` reduces its base with `b % m` first and `P1 + P2` has the same residue as `P1` modulo `P2` (no `u64` overflow). |
| src/transform.rs `mu` `factor > rest / factor` | `/` to `*` | The test then never breaks early; the loop reaches `factor == rest` for a prime rest, flips the sign once and ends with `rest == 1`, the same sign as `-sign` of the early exit (only slower). |
| src/transform.rs `add_mu_term` `sign < 0` | `<` to `<=` | `sign == 0` returns at the top of the function, so the case `sign == 0` never reaches this test. |
| src/transform.rs `write_binomial` `(n - k) % 2` | `-` to `+` | `n + k` and `n - k` have the same parity (k <= n). |
| src/transform.rs `write_binomial` `k < n` | `<` to `<=` | For `k == n` the factor `n - k` is 0, so `next_binomial` gives 0 and `coeff` is not used again. |
