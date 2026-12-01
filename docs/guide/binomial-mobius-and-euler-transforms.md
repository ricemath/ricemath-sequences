# Apply and invert binomial, Moebius, and Euler sequence transforms

Apply the binomial transform, the Moebius (Möbius) transform, the Euler transform, or their inverses to an `i128` sequence. Each function writes into a caller-owned buffer and checks every step for overflow.

## Transform a sequence and recover it

Use the [README setup](../../README.md#install). This block returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_sequences::{binomial_transform, euler_transform, inverse_binomial_transform};
use ricemath_sequences::{inverse_mobius_transform, mobius_transform};
use std::io::{Write, stdout};

let ones = [1_i128; 4]; // Dimensionless terms.
let mut doubled = [0_i128; 4];
binomial_transform(&ones, &mut doubled)?;
assert_eq!(doubled, [1, 2, 4, 8]);
let mut back = [0_i128; 4];
inverse_binomial_transform(&doubled, &mut back)?;
assert_eq!(back, ones);
let mut unit = [0_i128; 4];
mobius_transform(&ones, &mut unit)?;
assert_eq!(unit, [1, 0, 0, 0]);
inverse_mobius_transform(&unit, &mut back)?;
assert_eq!(back, ones);
let mut counts = [0_i128; 5];
let mut work = [0_i128; 5];
euler_transform(&[1_i128; 5], &mut counts, &mut work)?;
assert_eq!(counts, [1, 2, 3, 5, 7]);
writeln!(stdout(), "binomial={doubled:?}; euler={counts:?}")?;
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `a` / `b` | Dimensionless `i128` terms | Binomial: at most 128 terms | `InvalidInput` |
| `out` | Dimensionless terms | Length at least the input length | `InvalidInput` |
| `work` (Euler only) | Scratch terms | Length at least the input length | `InvalidInput` |

Binomial transforms index from zero. Moebius and Euler transforms index from one.

## Errors

`InvalidInput` names the argument that is too long or too short. `Overflow` means a checked term or partial sum did not fit `i128`; this can happen even when the final result would fit. Shorten the input. Buffer contents after an error are unspecified.

## Accuracy

Results are exact integers. The [report](../validation-report.json) has 13 rows for each binomial and Moebius transform, 11 for `euler_transform` and 10 for `inverse_euler_transform`. These counts describe fixtures; see the specs [transform](../../spec/transform.yaml) and [Euler](../../spec/euler_transform.yaml), and the [rustdoc source](../../src/transform.rs).

## Pitfalls

Mixing zero-based and one-based indexing gives a shifted sequence. The inverse functions undo only the matching transform.

## Related

Use [partition numbers](integer-partition-numbers.md) for p(n) directly. Use [the arithmetic functions page](totient-mobius-and-divisor-functions.md) for mu(n).
