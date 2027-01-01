# Blood language limits used by the foundation

Blood 0.0.25 has no 128-bit scalar. The public 128-bit forms therefore use
`(high_word, low_word)` pairs. Signed pairs are two's-complement bits. The private
`Wide` type does not appear in public signatures. The unsuffixed Fibonacci forms
return `u64`; the `_u128` forms provide the other Rust integer specialization.
These modules contain no floating-point APIs, so no `_f32` form is needed.

The access checker does not split one slice into disjoint simultaneous read and
write views. This complete small example demonstrates the rejected shape:

```blood
namespace demo

priv fn read_write(a: [u64], mut b: [u64]) { b[0u64] = a[0u64] }

pub fn main() {
    let values = [1u64, 0u64]
    read_write(values[0u64..1u64], mut values[1u64..2u64])
}
```

Its `package.blood` is:

```blood
Package { name: "demo", entry: "demo.main", caps: [] }
```

`BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check` (with
`ulimit -v 8388608`) refuses the simultaneous views with `live_view`. The port
uses a single mutable slice and explicit disjoint offsets for Massey scratch.
A future split-at-mutable primitive or disjoint-range proof could allow it to
reuse the slice-based Massey function. No function was omitted for this limit.

Inspection of the five Rust modules establishes these arithmetic needs:

- Fibonacci: unsigned checked addition, comparison and conversion to `u64`.
- Guess: signed Euclidean remainder, CRT products and symmetric subtraction,
  signed checked products and sums, and unsigned division for the remainders.
- Euler transform: signed checked addition, subtraction, multiplication and
  negation, then signed exact division.
- Arithmetic: unsigned checked powers, products and sums.
- Elementary: unsigned checked products, sums and differences, division and
  remainder, square root and conversions between signed and unsigned values.

Only operations needed by this port are added. Euler now uses checked signed
subtraction and negation, and truncating division by a positive index. Arithmetic
uses unsigned checked exponentiation. Both reuse the private two-word foundation.
No function from these modules was omitted, and neither has floating-point forms.
