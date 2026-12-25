# Methods of src/linear_recurrence.rs

## linear_recurrence_nth

Calculates term n of a_i = c_1 a_{i-1} + ... + c_k a_{i-k} with the first k terms given (i128).

Steps: reject empty coefficients, `init.len() != k` and `work.len() < k`. If n < k return init[n].
Otherwise copy init to a ring of k entries in `work`; for each index from k up to n compute the next
term as the sum of c_j times the ring entry for a_{i-j}, with checked i128 products and sums, and
write it over the oldest entry. Return the newest entry. Cost is k steps for each index up to n.
Any failed check is `Error::Overflow`. The recurrence is the definition; no source is needed.

## linear_recurrence_nth_mod

Calculates term n of the same recurrence mod p, with u64 coefficients and initial terms below p.

Steps the code does: check p >= 2, coefficients and initial terms below p, `work.len() >= 4 k`.
Keep two polynomials of degree below k in `work`: the running result R (start 1) and the square
S (start x). For each bit of n from the lowest: if the bit is set, R = R * S mod f; then S = S * S
mod f, where f(x) = x^k - c_1 x^(k-1) - ... - c_k (the reduction of a product folds the terms of
degree k and above using the coefficients). At the end term n = the sum of R's coefficients times
the initial terms. For k = 1 the start is S = c_1. This takes O(log n) polynomial products.
Source: Fiduccia 1985 names the method; nobody read it for this code (read: none), so this function
stays on the gap list.
