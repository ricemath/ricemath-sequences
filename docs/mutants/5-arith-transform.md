27 mutants not caught before this row, 1 killed by this row, 26 listed as equivalent (cargo-mutants was not re-run in this session, so these counts come from reading the code).

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/berlekamp_massey.rs line 109 | `+` to `*` in `size + 1` | `berlekamp_massey_work_buffer_boundary`, `berlekamp_massey_empty_sequence_work_boundary` |

## Equivalent

| Location | Mutation | Why it is equal |
|---|---|---|
| src/arith.rs line 35 (gcd) | `>` to `>=` | When `a == b` the swap exchanges two equal values. |
| src/arith.rs line 108 (is_prime) | `<` to `<=` | 2401 = 7^4 is removed by the small-prime loop before this line. |
| src/arith.rs line 108 | `<` to `==` | The line is only a shortcut; the strong test that follows is exact for every `u64`. |
| src/arith.rs line 108 | `*` to `+` | Same: the limit only chooses between the shortcut and the exact test. |
| src/arith.rs line 108 | `*` to `/` | Same: the limit becomes 1 and the exact test runs instead. |
| src/arith.rs line 132 (rho_divisor) | `<` to `<=` | An extra batch multiplies more differences into `q`; any divisor found is still a nontrivial divisor and `factor` sorts the primes. |
| src/arith.rs line 134 | `-` to `+` | A longer batch only does more steps of the same sequence; the result is still a valid divisor. |
| src/arith.rs line 170 (push) | `>` to `>=` | The equal case returned on the line before. |
| src/arith.rs line 197 (factor) | `<` to `<=` | `d` is odd, so it is never 1000. |
| src/arith.rs line 197 | `*` to `+` and `*` to `/` | Trial division runs longer, then the tail code (prime test, rho) gives the same factors. |
| src/arith.rs line 211 | `*` to `+`, `*` to `/`, `>` to `==`, `>` to `>=` | The tail is either a prime (pushed by the check or by `is_prime` on the stack) or goes to the stack, which gives the same factors; `d*d == n` cannot happen with no factor below 1000. |
| src/arith.rs line 229 | `*` to `+` and `*` to `/` | `m` has no factor below 1000 and is composite, so it is never a square by this test; the rho path finds the same primes for a square. |
| src/combinatorial.rs line 122 (catalan) | `>` to `==`, `>` to `>=` | Every `n` above about 130 overflows `u128` in the loop with the same `Error::Overflow` and reason. |
| src/elementary.rs line 113 (double_factorial) | `-` to `+` | For odd `n` the range starts at 3 instead of 1, and the factor 1 does not change the product. |
| src/fibonacci.rs line 188 (fibonacci_index) | `>` to `==`, `>` to `>=` | The equal case returned on the line before; the loop still ends with `None` at overflow. |
| src/transform.rs line 64 (mu) | `/` to `*` | The loop runs until `factor == rest`, and the flip of the sign for the last prime gives the same value as the break. |
| src/transform.rs line 104 (add_mu_term) | `<` to `<=` | The case `sign == 0` returned at the top. |
| src/transform.rs line 121 (write_binomial) | `-` to `+` | `(n - k) % 2` and `(n + k) % 2` are equal. |
| src/transform.rs line 123 | `<` to `<=` | For `k == n` the factor `n - k` is 0, so `next_binomial` gives 0 and the value is never used. |

## Timeouts (49)

All 49 mutants of src/arith.rs lines 25 to 240 that timed out change the loops of `gcd`, `pow_mod`, `strong_probable_prime`, `rho_divisor`, `push` and `factor`. `gcd` (`while b != 0`), `pow_mod` (`while e > 0`) and the `rho_divisor` loops (`while g == 1`, the `loop` that steps `ys`, and the outer `loop` over `c`) have no iteration counter. The `for` loops and `push` (`while let` with `i += 1`) have fixed bounds. A mutant that breaks the shrinking step of these loops (for example `-=` to `+=` in `gcd`, or `>>=` to `<<=`) can therefore run with no limit; that is why the test run timed out. This row does not change the code.
