# Count combinations, Catalan objects, set partitions, and permutation cycles

Compute binomial coefficients, Catalan numbers, Bell numbers, and unsigned Stirling numbers as exact dimensionless counts.
Methods use multiplicative recurrences, the Bell triangle, and Stirling recurrence bands.

## Choose the count for your objects

Use the [README setup](../../README.md#install). This block returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_sequences::{bell, binomial, catalan, stirling1, stirling2};
use std::io::Write;

let n = 5_u32; // Dimensionless element count or Catalan index.
let k = 2_u32; // Dimensionless subset size, block count, or cycle count.
let choices = binomial::<u64>(u64::from(n), u64::from(k))?;
let catalan_term = catalan::<u64>(n)?;
let sets = bell::<u64>(n)?;
let blocks = stirling2::<u64>(n, k)?;
let cycles = stirling1::<u64>(n, k)?;
assert_eq!(binomial::<u64>(0, 1)?, 0);
writeln!(
    std::io::stdout(),
    "choices={choices}, Catalan={catalan_term}"
)?;
writeln!(
    std::io::stdout(),
    "Bell={sets}, S2={blocks}, unsigned S1={cycles}"
)?;
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| Binomial `n`, `k` | Dimensionless counts | Every `u64`; `k > n` gives zero | Unrepresentable arguments rejected by Rust |
| Catalan/Bell `n` | Dimensionless index/count | Every `u32` | Unfitting result gives overflow |
| Stirling `n`, `k` | Dimensionless counts | `n <= 65_535`, `k: u32`; `k > n` gives zero | Larger `n` gives `InvalidInput` |
| Result type `T` | Dimensionless count | `u64` or `u128` | Other types do not implement sealed `Uint` |

## Errors

All functions return `Error::Overflow` when the exact count does not fit the selected type.
Retry with `u128` or reduce the problem size. Correct an invalid Stirling `n` before retrying.
Propagate errors with `?`; a zero count can be a valid result.

## Accuracy

Results are exact, with integer equality and no tolerance.
The [report](../validation-report.json) has, per type, 127 binomial, 83 Catalan, 63 Bell, and 128 rows for each Stirling kind.
Route X covers successful sympy comparisons; counts also include error cases. See the [spec](../../spec/combinatorial.yaml).

## Pitfalls

Bell counts partitions of a set; integer partitions are a different problem.
`stirling2` fixes the number of nonempty blocks; `stirling1` counts permutations with a fixed number of cycles and is unsigned.
Zero elements have one empty choice or partition. Positive elements cannot occupy zero nonempty blocks.
There is no `f32` API; floating factorial ratios can lose the exact integer result.

## Related

Use [factorials](factorials-and-figurate-numbers.md) for permutations, or [integer partitions](integer-partition-numbers.md) for sums.
The [function index](../../README.md#function-index) links every public function.
