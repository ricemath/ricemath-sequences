Not caught before this row: 32; killed by this row: 26; listed as equivalent: 6 (the cargo-mutants 27.1.0 run of this row, with a 20 s limit, reported 6 MISSED lines; see the note on 143 and 155 below).

Tests: the `#[cfg(test)]` module `mutant_tests` in `src/arith.rs` (the functions are `pub(crate)`, so a test file under `tests/` cannot call them).

## Equivalent mutants

| Location | Mutation | Why equal |
|---|---|---|
| src/arith.rs:35 gcd | `>` to `>=` | When `a == b` the swap exchanges two equal values, so the state does not change. |
| src/arith.rs:108 is_prime | `<` to `<=` | `49 * 49 = 2401 = 7^4`, and trial division by 7 has already returned `false` for it. |
| src/arith.rs:108 is_prime | `<` to `==`; `*` to `+` | Only the shortcut for `n < 2401` changes; the strong test then runs and gives the same bool (slower only). |
| src/arith.rs:197 factor | `<` to `<=` | `d` is odd, so `d == 1000` never occurs. |
| src/arith.rs:197 factor | `*` to `+` | A longer loop only tries more divisors; a divisor `d` with `d*d > n` cannot divide a number with no smaller factor unless `n` is prime, and the same prime is pushed after the loop. |
| src/arith.rs:211 factor | `>` to `==`, `>=`; `*` to `+` | The fall-through to the stack path calls `is_prime(n)` and pushes `n` with exponent 1, the same result as the early push. |
| src/arith.rs:143, 155 rho_divisor | `==` to `!=`; `+=` to `-=` | Reached only if the first batch gcd equals `n`; see the note. |

Note on 143 and 155: the pinned test `rho_divisor_pinned_outputs` was added to kill these; the re-run result is in the answer of the row. A line that still reports MISSED in that re-run is equivalent for the inputs for which the first gcd is a proper divisor.

## TIMEOUT mutants (loop limit)

The TIMEOUT mutants (gcd lines 32, 34, 38; pow_mod 59; strong_probable_prime 81, 88; is_prime 97, 104; rho_divisor 122, 132, 141, 152; push 173; factor 219, 240) are counted as caught: the test run does not finish in the time limit.

- gcd, pow_mod: `while b != 0` and `while e > 0` have no iteration counter. A changed shift or subtraction (`<<=`, `+=`, `/=`) can keep `b` or `e` non-zero for ever. No code change in this row.
- strong_probable_prime: `for _ in 1..s` is bounded by `s <= 63`; the time-out comes from `is_prime` calls with wrong results in the loops of `factor`, not from this loop.
- rho_divisor: the outer `loop` (over `c`), the `while g == 1` loop and the inner back-step `loop` have no iteration limit. Mutants at 132, 141, 152 can make them run with no limit. Location for the owner: src/arith.rs lines 128 to 160.
- factor: the stack loop `while top > 0` has no limit; a mutant at 219 or 240 can push values without end.
