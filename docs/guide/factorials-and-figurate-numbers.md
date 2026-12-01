# Compute factorials, derangements, polygonal and pyramidal numbers

Compute factorials, double factorials, derangements (subfactorials), and polygonal or pyramidal numbers as dimensionless integers.
Methods use checked products, the derangement recurrence, and factored figurate formulas.

## Count permutations and build figurate terms

Use the [README setup](../../README.md#install). This block returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_sequences::{double_factorial, factorial, polygonal, polygonal_index};
use ricemath_sequences::{pyramidal, subfactorial};
use std::io::Write;

let n = 5_u32; // Dimensionless count or index.
let sides = 3_u32; // Dimensionless number of polygon sides.
let permutations = factorial::<u64>(n)?;
let alternate = double_factorial::<u64>(n)?;
let derangements = subfactorial::<u64>(n)?;
let figurate = polygonal::<u64>(sides, u64::from(n))?;
let stacked = pyramidal::<u64>(sides, u64::from(n))?;
assert_eq!(polygonal_index(sides, figurate)?, Some(u64::from(n)));
writeln!(
    std::io::stdout(),
    "n!={permutations}, n!!={alternate}, !n={derangements}"
)?;
writeln!(
    std::io::stdout(),
    "polygonal={figurate}, pyramidal={stacked}"
)?;
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| Factorial-family `n` | Dimensionless count | Every `u32`; factorial fits `u64` through 20 and `u128` through 34 | Unfitting results give overflow |
| `s` | Dimensionless side count | `3..=u32::MAX` | `InvalidInput` for fewer sides |
| Figurate `n`, membership `x` | Dimensionless index/value | Every `u64` | Unrepresentable arguments rejected by Rust |
| Result type `T` | Dimensionless count | `u64` or `u128` | Other types rejected by Rust |

## Errors

Count functions return `Error::Overflow` when the result does not fit. Retry with `u128` or reduce inputs.
Polygonal functions return `Error::InvalidInput` for `s < 3`; correct the side count.
`polygonal_index` returns `Ok(None)` for a nonmember; propagate its input errors with `?`.

## Accuracy

Successful results are exact; there is no rounding tolerance.
The [report](../validation-report.json) records 43 rows per type for factorial and subfactorial, 73 for double factorial, 110 each for polygonal and pyramidal, and 141 membership rows.
Figurate functions have no route X; see the [spec](../../spec/elementary.yaml) for definition and property checks.

## Pitfalls

Double factorial multiplies every other integer; it is not factorial applied twice. Negative inputs are outside this API.
The empty products 0! and 0!! are one; the empty derangement count is also one.
Three sides gives triangular numbers; four gives squares. Pyramidal terms sum polygonal terms through `n`.
There is no `f32` API; keep counts and membership candidates in integer types.

## Related

Use [binomial and Stirling counts](binomial-catalan-bell-and-stirling-numbers.md) for choices and set partitions.
Use [Fibonacci membership](fibonacci-and-lucas-numbers.md) for another inverse sequence query.
