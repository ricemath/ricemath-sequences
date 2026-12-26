# Methods of src/combinatorial.rs

Results are exact. A result that does not fit the output type T is `Error::Overflow`.

## binomial

Calculates C(n, k) = n! / (k! (n-k)!); 0 when k > n.

Steps: set k = min(k, n-k); start r = 1; for i = 1..=k set r = r (n-k+i) / i with `checked_mul_div`
(the product and the exact division in one checked step; failure is Overflow).
Derivation: r_i = C(n-k+i, i). From C(m+i, i) = C(m+i-1, i-1) (m+i) / i, with m = n-k, the step is
exact at each i because each r_i is itself an integer.

## catalan

Calculates C_n = (2n)! / (n! (n+1)!). Steps: n above 1000 is Overflow; start c = 1; for m = 1..=n
set c = c (4m - 2) / (m + 1) with `checked_mul_div`.
Derivation: C_m / C_{m-1} = (2m)(2m-1) / (m (m+1)) = (4m - 2) / (m + 1).

## bell

Calculates the Bell number B_n. Steps the code does: n >= 64 is Overflow. It builds the Bell
triangle in a row of 64 u128 entries: each new row starts with the last entry of the previous row,
and each next entry is the entry to its left plus the entry above it; the answer is the last entry
of the row for n - 1 (B_0 = B_1 = 1). Sums are checked. The recurrence is from the spec; no source
was read, so this stays on the gap list.

## stirling2

Calculates S(n, k), Stirling numbers of the second kind (partitions of n things into k blocks).
Steps: shared band routine `stirling_band`: n above 65535 is InvalidInput for n; k > n gives 0;
k = 0 gives 1 only when n = 0; k = 1 gives 1. Otherwise with width w = n - k (w >= 128 is Overflow)
it runs k passes j = 1..=k over a work row of w entries, each entry = j times the entry before it in
the same pass plus its own value (checked); the last entry of the last pass is the result.
No source was read for this scheme; it stays on the gap list.

## stirling1

Calculates the unsigned Stirling number of the first kind c(n, k). Steps: the same band routine with
the coefficient (j + d - 1) in place of j (d is the position in the row), and w >= 35 is Overflow;
k = 1 is not special-cased. No source was read; it stays on the gap list.

## motzkin

Calculates the Motzkin number M_n. Steps: n above 200 is Overflow. Sum over k = 0..=n/2 of
binomial(n, 2k) * catalan(k) in u128 with checked products; more than one carry is Overflow.
The formula is from the text that asked for the function; the source was not read. Gap list.

## schroeder_large

Calculates the large Schroeder number. Steps: n above 200 is Overflow. Sum over k = 0..=n of
binomial(n + k, 2k) * catalan(k), kept in 129 bits (one carry allowed). The formula is from the
text that asked for it; no source was read. Gap list.

## schroeder_small

Calculates the small Schroeder number: 1 for n = 0, else the large number halved (it is even for
n >= 1); the halving uses the carry as bit 128. Same formula source and limits as schroeder_large.
Gap list.

## zigzag_work_len

Calculates the `work` length that `zigzag`, `bernoulli` and `genocchi` need for a given n:
2 (n + 1), saturating at `usize::MAX`. A definition of the helper.

## zigzag

Calculates the zigzag (up/down) number A_n. Steps: n above 200 is Overflow; `work` must have
2 (n + 1) entries (else InvalidInput for `work`). Two rows of n + 1 entries: the row starts as [1];
for each m = 1..=n the new row has 0 first and then the running (checked) sums of the old row read
backwards over its first m entries; the rows swap. The answer is the last entry after n rounds.
No source was read for this scheme; it stays on the gap list.

## bernoulli

Calculates the Bernoulli number B_n as (numerator, denominator). B_0 = 1/1, B_1 = -1/2,
odd n > 1 gives 0/1, n >= 64 is Overflow. For even n: z = zigzag(n - 1); num = n z (checked);
den = 2^n (2^n - 1); both are divided by their gcd; the sign is negative when n / 2 is odd, else
positive (so B_2 = 1/6). The identity is from the text that asked for it; no source was read. Gap list.

## genocchi

Calculates the Genocchi number G_n. G_0 = 0, G_1 = 1, odd n > 1 gives 0. For even n: z = zigzag(n - 1);
num = n z (checked); the magnitude is num >> (n - 1) (0 when n - 1 >= 128); the sign is negative when
n / 2 is odd. The identity is from the text that asked for it; no source was read. Gap list.
