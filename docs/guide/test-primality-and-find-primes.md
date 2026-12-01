# Test primality and find the next, previous, or nth prime

Test primality and find neighboring primes or prime prefixes as exact dimensionless `u64` integers.
Primality uses deterministic Miller-Rabin testing; searches walk candidate integers.

## Test a candidate and list the first primes

Use the [README setup](../../README.md#install). This block returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_sequences::{Error, is_prime, next_prime, nth_prime, prev_prime, primes_into};
use std::io::Write;

let n = 17_u64; // Dimensionless candidate, not a prime index.
let above = next_prime(n)?;
let below = prev_prime(n)?;
let mut prefix = [0_u64; 5];
primes_into(&mut prefix);
assert_eq!(prefix.last(), Some(&nth_prime(5)?));
assert!(matches!(prev_prime(2), Err(Error::NoValue { .. })));
writeln!(
    std::io::stdout(),
    "{n} prime: {}; below={below}, above={above}",
    is_prime(n)
)?;
writeln!(std::io::stdout(), "first primes={prefix:?}")?;
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| Candidate/bound `n` | Dimensionless integer | Every `u64`; values below two are not prime | Rust rejects unrepresentable arguments |
| `nth_prime` index `n` | Dimensionless one-based index | `1..=u32::MAX` | Zero gives `InvalidInput`; result can overflow |
| `out` | Dimensionless primes | Caller-owned `u64` slice, including empty | No error return |

## Errors

`next_prime` returns `Error::Overflow` when no greater prime fits (`n >= 18_446_744_073_709_551_557`).
`prev_prime` returns `Error::NoValue` for `n <= 2`; handle this boundary before searching downward.
`nth_prime(0)` gives `InvalidInput`. Correct the index; propagate search overflow with `?`.
`primes_into` returns `()`. `is_prime` returns a bool without errors.

## Accuracy

Primality is deterministic for every `u64`; results have no rounding tolerance.
The [report](../validation-report.json) has 215 primality rows, all with route X, plus 11 next-prime, 9 previous-prime, 4 prefix, and 8 nth-prime rows.
Those counts describe fixtures; see the [spec](../../spec/primes.yaml) and [current rustdoc source](../../src/primes.rs) for contracts.

## Pitfalls

Neighbors are strictly above or below the input, even if it is prime. One is not prime; indexing starts at one.
`nth_prime` walks candidates; large-index prime counting is deferred in [PLAN](../../PLAN.md).
There is no `f32` API; converting large integer candidates through floats can change them.

## Related

Use the [function index](../../README.md#function-index) for `totient`, `mobius`, and divisor functions.
Use [Fibonacci membership](fibonacci-and-lucas-numbers.md) for membership in another integer sequence.
