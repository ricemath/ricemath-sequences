# Methods of src/partitions.rs

Both functions fill `out` with the terms for 0..out.len(): out[0] = 1 and the others start at 0.
Each addition is checked in u128 and the result must fit T, else `Error::Overflow`.

## partitions_into

Calculates the partition numbers p(0..). Steps: for k = 1 up to len - 1, for i = k up to len - 1
in rising order: out[i] += out[i-k].
Derivation: the generating function is the product over k >= 1 of 1 / (1 - x^k), and
1 / (1 - x^k) = 1 + x^k + x^(2k) + .... Multiplying a series A by it gives B with B_i = A_i + B_(i-k).
In place and in rising order out[i-k] already holds B_(i-k), so one pass for each k is one factor.

## distinct_partitions_into

Calculates the numbers of partitions into distinct parts, q(0..). Steps: the same, but i runs in
falling order: out[i] += out[i-k].
Derivation: the generating function is the product over k >= 1 of (1 + x^k). Multiplying A by
(1 + x^k) gives B_i = A_i + A_(i-k). In falling order out[i-k] has not changed yet, so it is A_(i-k).
