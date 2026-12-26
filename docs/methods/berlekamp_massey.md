# Methods of src/berlekamp_massey.rs

## berlekamp_massey

Calculates the shortest linear recurrence that produces a sequence over GF(p): the length L and the
coefficients c_1..c_L with seq[i] = c_1 seq[i-1] + ... + c_L seq[i-L] for each i >= L.

Steps the code does:
1. Check: p must be prime (`is_prime`), else `InvalidInput` for `p`; every element of seq must be
   below p, else `InvalidInput` for `seq`; `out.len() >= seq.len()` and `work.len() >= 2 (len + 1)`.
2. Keep a connection polynomial C in `out` (zero, with the implicit constant term 1), a saved
   polynomial B in the first half of `work` (B = 1), and L = 0, shift m = 1, last discrepancy b = 1.
3. For each index n: the discrepancy d = seq[n] minus the sum of C[j] seq[n-j-1] for j < L (mod p).
   If d = 0 then m = m + 1. Otherwise: copy C to a scratch copy; set C[j] = C[j] - (d / b) B[j + 1 - m]
   (mod p; the inverse of b is b^(p-2) by Fermat); if L <= n / 2 then L = n + 1 - L, B = the old C,
   b = d, m = 1; else m = m + 1.
4. At the end negate the first L entries of `out`, so they are the coefficients c_1..c_L.
Returns L. All arithmetic mod p uses `mul_mod`, `pow_mod` and a subtraction that cannot overflow.
Valid range: p prime below 2^64. The fixed tests have 2 L <= len, which makes the result unique.
Source: Massey 1969 names the algorithm; nobody read it for this code (read: none), so this function
stays on the gap list.
