# Methods of src/elementary.rs

A result that does not fit the output type T is `Error::Overflow`. Sums and products are checked.

## factorial

Calculates n! = 1 * 2 * ... * n (0! = 1). Steps: multiply k = 2..=n into a u128. The definition.

## double_factorial

Calculates n!! = n (n-2) (n-4) ... down to 1 or 2 (0!! = 1). Steps: multiply k from 2 - n % 2 up to n
in steps of 2. The definition.

## subfactorial

Calculates the derangement number D(n) = n! sum_{i=0..n} (-1)^i / i!.
Steps: value = 1; for k = 1..=n: value = k value + 1 if k is even, k value - 1 if k is odd (checked).
Derivation: D(n) = n (n-1)! sum_{i<n} (-1)^i / i! + n! (-1)^n / n! = n D(n-1) + (-1)^n.

## polygonal

Calculates the n-th s-gonal number P(s, n); s >= 3 else InvalidInput for `s`.
Equation: P(s, n) = n + (s-2) n (n-1) / 2. Steps: n(n-1)/2 by `checked_mul_div`, times (s-2), plus n.
Derivation: the s-gonal numbers are the partial sums of the arithmetic progression 1, 1 + (s-2),
1 + 2 (s-2), ...; the sum of the first n terms is n + (s-2) (0 + 1 + ... + (n-1)).

## pyramidal

Calculates the n-th s-gonal pyramidal number, the sum of P(s, m) for m = 1..=n; s >= 3.
Equation: n (n+1) / 2 + (s-2) (n+1) n (n-1) / 6.
Derivation: the sum of m is n(n+1)/2 and the sum of m(m-1)/2 over m = 1..=n is C(n+1, 3) (hockey stick).
Steps: the product (n+1) n (n-1) is divided by 2 and 3 before the multiplication (so it is exact and
checked), times (s-2), plus n(n+1)/2.

## polygonal_index

Calculates the index n with P(s, x) = n for a value x, or None; s >= 3.
Equation: (s-2) n^2 - (s-4) n - 2x = 0, so n = ((s-4) + sqrt((s-4)^2 + 8 (s-2) x)) / (2 (s-2)).
Steps: x = 0 gives Some(0); d = (s-4)^2 + 8 (s-2) x; r = integer square root; None if r^2 != d;
numerator r + (s-4); None unless it is divisible by 2 (s-2); the quotient must fit u64.
Derivation: set P(s, n) = x in the polygonal equation and solve the quadratic.
