# Find linear recurrences with Berlekamp-Massey and compute recurrence terms

Find the shortest linear recurrence of a sequence with Berlekamp-Massey (Massey 1969), guess an integer recurrence, and compute the n-th term exactly or modulo p with Fiduccia's method.

## Compute the n-th term and find the recurrence

Use the [README setup](../../README.md#install). This block returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_sequences::{Error, berlekamp_massey, guess_linear_recurrence};
use ricemath_sequences::{linear_recurrence_nth, linear_recurrence_nth_mod};
use std::io::{Write, stdout};

let coeffs = [1_i128, 1]; // Dimensionless: a(n) = a(n-1) + a(n-2).
let init = [0_i128, 1];
let mut work = [0_i128; 2];
let term = linear_recurrence_nth(&coeffs, &init, 10, &mut work)?;
assert_eq!(term, 55);
let mut work_mod = [0_u64; 8];
assert_eq!(
    linear_recurrence_nth_mod(&[1, 1], &[0, 1], 10, 7, &mut work_mod)?,
    6
);
let mut out = [0_u64; 8];
let mut scratch = [0_u64; 18];
let order = berlekamp_massey(&[0, 1, 1, 2, 3, 5, 1, 6], 7, &mut out, &mut scratch)?;
assert_eq!(order, 2);
let mut found = [0_i128; 8];
let mut guess_work = [0_u64; 42];
let seq = [0_i128, 1, 1, 2, 3, 5, 8, 13];
assert_eq!(
    guess_linear_recurrence(&seq, &mut found, &mut guess_work)?,
    Some(2)
);
assert!(matches!(
    linear_recurrence_nth(&[], &[], 3, &mut []),
    Err(Error::InvalidInput { .. })
));
writeln!(stdout(), "a(10)={term}; order={order}")?;
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `coeffs`, `init` | Dimensionless terms | Non-empty, same length L | `InvalidInput` |
| `p` | Dimensionless modulus | Berlekamp-Massey: prime; modular term: `p >= 2` | `InvalidInput` |
| `work` | Scratch terms | Exact: L; modular: 4 L; Berlekamp-Massey: 2N + 2; guess: 5N + 2 (N = input length) | `InvalidInput` |
| `out` | Coefficients | Length at least N | `InvalidInput` |

## Errors

`InvalidInput` names the bad argument. `Overflow` means an exact step did not fit `i128`; use the modular function. `guess_linear_recurrence` returns `Ok(None)` when it finds no supported integer recurrence.

## Accuracy

Results are exact. A guess is checked against the supplied terms only, not unseen terms. The [report](../validation-report.json) has 13 Berlekamp-Massey, 19 exact-term, 13 modular-term and 17 guess rows. These counts describe fixtures; see the specs [Berlekamp-Massey](../../spec/berlekamp_massey.yaml), [recurrence](../../spec/linear_recurrence.yaml) and [guess](../../spec/guess.yaml).

## Pitfalls

Input residues must be below `p`. Too few terms can give a shorter recurrence than the true one.

## Related

Use [Fibonacci numbers](fibonacci-and-lucas-numbers.md) for the Fibonacci recurrence directly. Use [the transforms page](binomial-mobius-and-euler-transforms.md) for sequence transforms.
