# Compute Euler's totient, Moebius function, divisors, and prime-factor counts

Compute Euler's totient phi(n), the Moebius (Möbius) function mu(n), the number of divisors, the divisor sum sigma_k, and the prime-factor counts omega and Omega of a positive `u64`. All results are exact dimensionless integers.

## Compute the arithmetic functions of one integer

Use the [README setup](../../README.md#install). This block returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_sequences::{
    Error, big_omega, divisor_count, divisor_sigma, mobius, omega, totient,
};
use std::io::{Write, stdout};

let n = 12_u64; // Dimensionless positive integer.
assert_eq!(totient(36)?, 12);
assert_eq!(mobius(30)?, -1);
let divisors = divisor_count(n)?;
let sum = divisor_sigma::<u64>(1, n)?;
assert_eq!((divisors, sum), (6, 28));
assert_eq!((omega(n)?, big_omega(n)?), (2, 3));
assert!(matches!(totient(0), Err(Error::InvalidInput { .. })));
writeln!(stdout(), "d({n})={divisors}, sigma_1({n})={sum}")?;
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `n` | Dimensionless integer | `n >= 1`, any `u64` | Zero gives `InvalidInput` |
| `k` of `divisor_sigma` | Dimensionless exponent | Any `u32`; `k = 0` gives the divisor count | Result can overflow |

## Errors

Every function returns `InvalidInput` for `n = 0`. `divisor_sigma` returns `Overflow` when the sum does not fit `T` (`u64` or `u128`). Use `u128` or a smaller `k`.

## Accuracy

Results are exact integers with no tolerance. The [report](../validation-report.json) has 114 rows for each of `totient`, `mobius`, `divisor_count`, `omega` and `big_omega`, and 220 rows for `divisor_sigma`. These counts describe fixtures; see the [spec](../../spec/arithmetic.yaml) and [rustdoc source](../../src/arithmetic.rs).

## Pitfalls

`mobius` returns `i8`: zero for a repeated prime factor, otherwise 1 or -1. `omega` counts each prime once; `big_omega` counts with multiplicity. `divisor_sigma` takes `k` first, then `n`.

## Related

Use [primality and prime search](test-primality-and-find-primes.md) to test or find primes. Use [the transforms page](binomial-mobius-and-euler-transforms.md) for the Moebius transform of a sequence.
