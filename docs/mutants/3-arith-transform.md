Mutants not caught before this row: 29; killed by this row: 3; listed as equivalent: 26.

Killed: `push` line 176 col 38 `-`→`+` and `-`→`/` (test `arith::tests::push_into_a_full_list_keeps_the_count`: a full list makes `copy_within` run out of range); `mu` line 64 col 26 `/`→`*` (test `transform::tests::mu_stops_at_the_square_root`: the loop no longer stops at the square root, so the run for a prime near 10^9 does not end in the time limit).

## Equivalent mutants

| Location | Mutation | Why equal |
|---|---|---|
| arith.rs 35 gcd | `>`→`>=` | When `a == b` the swap exchanges equal values. |
| arith.rs 108 is_prime | `<`→`<=` | `49*49 = 2401 = 7^4`, and 7 is in the small-prime table, so 2401 returns false before this line. |
| arith.rs 108 is_prime | `<`→`==` | Every `n` below 2401 that reaches the line goes to the strong test instead, which is exact for every `u64`. |
| arith.rs 108 is_prime | `*`→`+` | The threshold becomes 98; the strong test is exact, so the answer for 98 <= n < 2401 does not change. |
| arith.rs 108 is_prime | `*`→`/` | The threshold becomes 1, so every `n` goes to the strong test, which is exact. |
| arith.rs 132 rho_divisor | `<`→`<=` | The extra pass at `k == r` runs `min(128, 0) = 0` products and leaves `q` and `g` as they were; `g == 1` there, so the outer loop goes on and rewrites `ys`. |
| arith.rs 134 rho_divisor | `-`→`+` | `r` is a power of two, so `r - k >= 128` for every `k > 0` that is reached, and for `k = 0` both forms give `min(128, r)`. |
| arith.rs 170 push | `>`→`>=` | The line before returns when `entry.0 == p`, so the equal case never reaches the comparison. |
| arith.rs 197 factor | `<`→`<=` | `d` is odd and never equals 1000. |
| arith.rs 197 factor | `*`→`+`, `*`→`/` | The loop only runs more trial divisions; `n` has no divisor below `d`, and the code after the loop gives the same factors (prime tail by line 211 or by `is_prime`). |
| arith.rs 211 factor | `*`→`+`, `*`→`/`, `>`→`==`, `>`→`>=` | When the shortcut is not taken, the stack path calls `is_prime(n)` and pushes the same prime with exponent 1; `d*d == n` cannot occur because `n` has no divisor below `d`. |
| arith.rs 229 factor | `*`→`+`, `*`→`/` | `isqrt(m)+isqrt(m) == m` holds only for m = 2 or 4, and `r/r == m` only for m = 1; none reaches the line (a prime or 1 is handled before, and `m` has no factor below 1000). |
| berlekamp_massey.rs 109 | `+`→`*` | `previous[size]` is never read: the index is `j + 1 - shift` with `j < size` and `shift >= 1`; for `size = 0` no loop runs. |
| combinatorial.rs 122 catalan | `>`→`==`, `>`→`>=` | `C(n)` does not fit `u128` for n well below 1000, so the loop returns the same `Error::Overflow` with the same reason text. |
| elementary.rs 113 double_factorial | `-`→`+` | For even `n` the term `n % 2` is 0; for odd `n` the start 3 instead of 1 drops only the factor 1. |
| fibonacci.rs 188 fibonacci_index | `>`→`==`, `>`→`>=` | `a == x` returns before this line, and without the early `None` the loop reaches the `checked_add` overflow end, which returns `None` as `a != x`. |
| transform.rs 104 add_mu_term | `<`→`<=` | `sign == 0` returns on the first line. |
| transform.rs 121 write_binomial | `-`→`+` | `(n - k) % 2` and `(n + k) % 2` have the same parity. |
| transform.rs 123 write_binomial | `<`→`<=` | At `k == n` the next coefficient is `coeff * 0 / (n+1) = 0`, which cannot overflow and is not used. |

## Timeout mutants (47): does the loop have an iteration limit?

Rule used: a loop has a limit when its counter is bounded by a fixed range or by a value that shrinks or grows to a fixed end; otherwise it has none.

| Location | Mutations | Limit? |
|---|---|---|
| arith.rs 25 gcd | return 1 | Bounded, but the callers (`rho_divisor`) never see a real divisor and loop over `c` with no limit. |
| arith.rs 32, 34 gcd | `>>=`→`<<=` | No limit: `a` or `b` may stay nonzero, and the loop `while b != 0` has no counter. |
| arith.rs 38 gcd | `-=`→`+=`, `/=` | No limit: `b` does not go to 0 (a debug build stops only at `u128` overflow after about 2^128 / a steps). |
| arith.rs 50 mul_mod | constant results, `*`→`+`, `%`→`+`, `%`→`/` | The functions have no loop; the callers (`pow_mod`, `strong_probable_prime`, `rho_divisor`) have a wrong result and `rho_divisor` has no limit on `c`. |
| arith.rs 57, 58 pow_mod | `%`→`/`, constant | Loop bounded by the bits of `e` (64 passes). Timeouts come from `rho_divisor` callers. |
| arith.rs 59 pow_mod | `>`→`==`, `>`→`>=` | No limit: with `e == 0` (or `>= 0`) the body runs and `e >>= 1` keeps 0. |
| arith.rs 60, 64 pow_mod | `&`→`|`, `==`→`!=`, `>>=`→`<<=` | Bounded for `<<=` (64 passes to 0); the others change the result only, and the timeout is in the callers. |
| arith.rs 79 to 88 strong_probable_prime, 97 to 104 is_prime | result, `-`, `>>`, `||`, `==` | Loops bounded by `s <= 63` and by the 15-entry table; timeouts come from `factor` that calls `rho_divisor` with a wrong `is_prime`: a composite `m` is pushed, or a prime is split with no end. |
| arith.rs 122, 132, 139, 141, 147, 152, 155 rho_divisor | `%`→`/`, `<`→`==`/`>`, `==`→`!=`, `+=`→`*=`, `*=`→`/=`, `>`→`<`, `!=`→`==` | No limit: the outer loop over `c` and the loops `while g == 1`, `while k < r` and the backtrack `loop` have no counter. `k += 128`→`k *= 128` keeps `k = 0`. Location to report: arith.rs 132 to 155. |
| arith.rs 173 push | `+=`→`*=` | Bounded by `MAX_FACTORS` (the loop `while let Some(entry)`); the timeout is in the caller. |
| arith.rs 197 factor | `&&`→`||` | Bounded in theory by `d*d > n` (about 2^32 passes), in practice no useful limit. |
| arith.rs 200 factor | `/=`→`%=` | No limit: `n` becomes 0 and `0 % d == 0` stays true. |
| arith.rs 206 factor | `+=`→`-=` | No limit: `d` goes down to 1 and 0 (underflow or `n % 1 == 0`). |
| arith.rs 219 factor | `-=`→`+=`, `/=` | No limit: `top` grows or stays, and the stack loop `while top > 0` does not end. |
| arith.rs 240 factor | `/`→`%` | No limit: `m % g` gives 0 or a wrong factor and the stack loop repeats. |

No code was changed for these loops (this row changes tests only). The locations with no limit are in the answer of the row: arith.rs lines 32 to 38 (gcd), 59 (pow_mod), 132 to 155 (rho_divisor), 200, 206, 219 and 240 (factor).
