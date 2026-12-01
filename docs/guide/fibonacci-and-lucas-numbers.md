# Compute Fibonacci and Lucas numbers, prefixes, and membership

Compute exact Fibonacci and Lucas numbers, zero-based prefixes, and Fibonacci membership as dimensionless integers.
The method is the checked addition recurrence with different starting values.

## Compute a term and check its index

Use the local dependency setup in the [README](../../README.md#install).
This block is a function body returning `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_sequences::{Error, fibonacci, fibonacci_index, fibonacci_into, lucas};
use std::io::Write;

let n = 10_u32; // Dimensionless, zero-based index.
let term = fibonacci::<u64>(n)?;
let companion = lucas::<u64>(n)?;
let mut prefix = [0_u64; 11];
fibonacci_into(&mut prefix)?;
assert_eq!(prefix.last(), Some(&term));
assert_eq!(fibonacci_index(u128::from(term)), Some(n));
assert!(matches!(fibonacci::<u64>(94), Err(Error::Overflow { .. })));
writeln!(
    std::io::stdout(),
    "F({n})={term}, L({n})={companion}; {prefix:?}"
)?;
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `n` | Dimensionless index | `u32`; F fits `u64` through 93, `u128` through 186 | Unrepresentable input rejected by Rust; unfitting result overflows |
| `out` | Dimensionless terms | Caller slice of `u64` or `u128`, including empty | Overflow if a term does not fit |
| `x` | Dimensionless candidate | Every `u128` for `fibonacci_index` | `None` for nonmembers |

## Errors

`fibonacci`, `lucas`, and `fibonacci_into` return `Error::Overflow` if a term does not fit.
Retry with `u128` after `u64` overflow, or reduce the index or prefix length.
Discard the prefix after an error. Membership returns `Option`, without an error.

## Accuracy

Successful results are exact, with no rounding tolerance.
The [report](../validation-report.json) records 203 rows per type for `fibonacci` and `lucas`, 10 per type for `fibonacci_into`, and 43 membership rows.
These are fixture counts, not a proof of every input; see the [spec](../../spec/fibonacci.yaml).

## Pitfalls

F(0) is zero; L(0) is two. Both follow the same addition recurrence.
Prefix length is the number of terms, not the last index. The duplicate Fibonacci value one maps to index one.
There is no `f32` API: choose `u64` or `u128`, rather than converting through a float.

## Related

Use [factorials and figurate numbers](factorials-and-figurate-numbers.md) for other named sequences.
The [function index](../../README.md#function-index) also lists `linear_recurrence_nth` and `linear_recurrence_nth_mod`.
