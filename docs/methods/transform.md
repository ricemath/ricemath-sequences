# Methods of src/transform.rs

Slices hold a_0.. for the binomial pair and a_1.. (entry i is a_(i+1)) for the Moebius pair.
All arithmetic is checked i128; a failed check is `Error::Overflow`. `out.len() >= a.len()` is needed.

## binomial_transform

Definition: b_n = sum over k = 0..=n of C(n, k) a_k. Steps: for each n, the binomial coefficient is
updated from C(n, k) to C(n, k+1) = C(n, k) (n-k) / (k+1) with `checked_mul_div` in u128. At most
128 terms (else InvalidInput for `a`).

## inverse_binomial_transform

Definition: b_n = sum over k = 0..=n of (-1)^(n-k) C(n, k) a_k. The steps are those of the binomial
transform with the sign of the terms with odd n - k flipped. At most 128 terms.

## mobius_transform

Definition: b_n = sum over d | n of mu(n/d) a_d (n from 1). Steps: for each n test each d <= n for
divisibility; add or subtract a_d, or skip it, by the sign mu(n/d) computed by trial division in u128.

## inverse_mobius_transform

Definition: b_n = sum over d | n of a_d. Steps: for each n add a_d for each divisor d of n.
