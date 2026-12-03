package sequences

import "math/bits"

// PartitionsInto writes dimensionless p(n), the coefficient of x^n in product 1/(1-x^k).
// out starts at n=0; empty output succeeds. ErrOverflow marks a sum above U128
// or a term above T. Output contents after an error are unspecified.
func PartitionsInto[T Uint[T]](out []T) error {
	if err := partitionInitialize(out); err != nil {
		return err
	}
	for k := 1; k < len(out); k++ {
		for i := k; i < len(out); i++ {
			if err := partitionAdd(out, i, k); err != nil {
				return err
			}
		}
	}
	return nil
}

// DistinctPartitionsInto writes dimensionless q(n), the coefficient of x^n in product (1+x^k).
// out starts at n=0; empty output succeeds. ErrOverflow marks a sum above U128
// or a term above T. Output contents after an error are unspecified.
func DistinctPartitionsInto[T Uint[T]](out []T) error {
	if err := partitionInitialize(out); err != nil {
		return err
	}
	for k := 1; k < len(out); k++ {
		for i := len(out) - 1; i >= k; i-- {
			if err := partitionAdd(out, i, k); err != nil {
				return err
			}
		}
	}
	return nil
}

func partitionInitialize[T Uint[T]](out []T) error {
	clear(out)
	if len(out) > 0 {
		seed, err := fit[T](U128{Lo: 1}, "partition seed")
		if err != nil {
			return err
		}
		out[0] = seed
	}
	return nil
}

func partitionAdd[T Uint[T]](out []T, i, k int) error {
	a, b := out[i].ToU128(), out[i-k].ToU128()
	lo, carry := bits.Add64(a.Lo, b.Lo, 0)
	hi, carry := bits.Add64(a.Hi, b.Hi, carry)
	if carry != 0 {
		return &OverflowError{Reason: "partition sum"}
	}
	term, err := fit[T](U128{Hi: hi, Lo: lo}, "partition term")
	if err != nil {
		return err
	}
	out[i] = term
	return nil
}
