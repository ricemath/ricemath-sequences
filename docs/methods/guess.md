# Methods of src/guess.rs

## guess_linear_recurrence

Finds an integer linear recurrence of length L with 2 L <= len for a sequence of i128, or None.

Steps the code does:
1. Check `out.len() >= len` and `work.len() >= 5 len + 2`.
2. Reduce the sequence mod P1 = 2^61 - 1 (Euclidean remainder) and run `berlekamp_massey`; if the
   length L found exceeds len / 2 return None. Save the coefficients.
3. Reduce mod P2 = 2^31 - 1 and run it again; if its length differs from L return None.
4. Lift each pair of residues (r1 mod P1, r2 mod P2) by the Chinese remainder theorem to the
   symmetric range around 0 of the modulus P1 P2 (below 2^92, so the intermediates fit i128).
5. Verify exactly in i128: for each index i >= L the sum of c_j seq[i-j] must equal seq[i], with
   checked products and sums. A failure of the equation gives None; a product that does not fit i128
   is `Error::Overflow`.
Returns Some(L). L = 0 is possible. Source: see berlekamp_massey; the Massey work was not read, so
this function stays on the gap list.
