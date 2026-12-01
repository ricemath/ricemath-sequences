# Count integer partitions and partitions into distinct parts

Compute exact integer partition counts p(n) and distinct-part partition counts q(n) as dimensionless integer prefixes. The method expands the generating products in place, like a coin-change count.

## Fill counts from zero through your target

Use the [README setup](../../README.md#install). This block returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_sequences::{distinct_partitions_into, partitions_into};
use std::io::{Write, stdout};

let mut all = [0_u64; 6]; // Dimensionless counts at indices 0 through 5.
let mut distinct = [0_u64; 6];
partitions_into(&mut all)?;
distinct_partitions_into(&mut distinct)?;
assert!(all.iter().zip(distinct).all(|(p, q)| *p >= q));
partitions_into(&mut [0_u64; 0])?;
writeln!(stdout(), "p(n)={all:?}; q(n)={distinct:?}")?;
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `out` for `partitions_into` | Dimensionless counts | Empty allowed; p indices through 416 (`u64`) or 1458 (`u128`) | Overflow beyond fitting terms |
| `out` for `distinct_partitions_into` | Dimensionless counts | Empty allowed; q indices through 791 (`u64`) or 2821 (`u128`) | Overflow beyond fitting terms |
| Result type `T` | Dimensionless count | `u64` or `u128` | Other types rejected by Rust |

## Errors

Both functions return `Error::Overflow` when a term does not fit. Buffer contents after an error are unspecified. Discard failed output, shorten the prefix, or retry in a `u128` buffer. Empty buffers succeed. No separate work buffer is needed.

## Accuracy

Every successful term is exact; comparisons use integer equality, without a tolerance. The [report](../validation-report.json) records 9 rows for each function/type pair, including overflow cases. Route X checks p(n), not q(n); the [spec](../../spec/partitions.yaml) also names Euler's odd-parts identity and pentagonal recurrence checks.

## Pitfalls

A target index `n` needs a buffer of length `n + 1`. Both sequences start with one at index zero. Order of summands does not distinguish partitions; distinct parts cannot repeat. Integer partitions differ from Bell set partitions. There is no `f32` API or floating approximation.

## Related

Use [Bell and Stirling numbers](binomial-catalan-bell-and-stirling-numbers.md) for partitions of labelled sets. Use [Fibonacci prefixes](fibonacci-and-lucas-numbers.md) for the same caller-owned slice pattern. The [function index](../../README.md#function-index) also lists `euler_transform` for sequence transforms.
