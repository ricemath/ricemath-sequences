# Methods of src/euler_transform.rs

Terms are indexed from 1: slice entry i holds a_(i+1). b_0 = 1 is implicit and is not stored.
All arithmetic is checked i128; a failed check is `Error::Overflow`. `out` and `work` must hold at
least a.len() entries (else InvalidInput).

## euler_transform

Calculates b from a, where sum b_n x^n = product over k >= 1 of (1 - x^k)^(-a_k).
Steps: c_k = sum over d | k of d a_d (stored in `work`); then for n = 1..=len:
b_n = (c_n + sum over k < n of c_k b_(n-k)) / n, with an integer division.
Derivation: take B(x) = product (1 - x^k)^(-a_k). Then x B'(x) / B(x) = sum_k a_k k x^k / (1 - x^k)
= sum_n c_n x^n with c_n = sum_{d | n} d a_d. Hence n b_n = sum_{k=1..n} c_k b_(n-k) with b_0 = 1.
The division by n is exact when a is a list of integers, so `/` loses nothing.

## inverse_euler_transform

Calculates a from b, the inverse. Steps: c_n = n b_n - sum over k < n of c_k b_(n-k) (stored in
`work`); then a_n = (1/n) sum over d | n of mu(n/d) c_d, with the Moebius function mu computed by trial
division.
Derivation: the recurrence of euler_transform solved for c_n gives the first step; the relation
c_n = sum_{d | n} d a_d is inverted by Moebius inversion to d a_d = sum_{e | d} mu(d/e) c_e.
