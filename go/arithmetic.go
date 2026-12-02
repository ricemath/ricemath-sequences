package sequences

import "math/big"

const divisorReason = "the divisor sum does not fit the output type"

func factors(n uint64) (factorBuffer, error) {
	var f factorBuffer
	if n == 0 {
		return f, &InvalidInputError{Name: "n", Reason: "must be positive"}
	}
	factor(n, &f)
	return f, nil
}

// Totient returns the dimensionless count product p^(e-1)*(p-1) for n; zero n gives ErrInvalidInput named n.
func Totient(n uint64) (uint64, error) {
	f, err := factors(n)
	r := uint64(1)
	for _, v := range f {
		if v.e != 0 {
			term := v.p - 1
			for j := uint32(1); j < v.e; j++ {
				term *= v.p
			}
			r *= term
		}
	}
	return r, err
}

// Mobius returns the dimensionless square-free sign (-1)^omega, or zero; zero n gives ErrInvalidInput named n.
func Mobius(n uint64) (int8, error) {
	f, err := factors(n)
	r := int8(1)
	for _, v := range f {
		if v.e > 1 {
			return 0, nil
		}
		if v.e != 0 {
			r = -r
		}
	}
	return r, err
}

// DivisorCount returns the dimensionless count product (e+1); zero n gives ErrInvalidInput named n.
func DivisorCount(n uint64) (uint64, error) {
	f, err := factors(n)
	r := uint64(1)
	for _, v := range f {
		if v.e != 0 {
			r *= uint64(v.e) + 1
		}
	}
	return r, err
}

// DivisorSigma returns the dimensionless integer sum of d^k over positive divisors d of n.
// Zero n gives ErrInvalidInput named n; a sum above T gives ErrOverflow.
func DivisorSigma[T Uint[T]](k uint32, n uint64) (T, error) {
	var zero T
	f, err := factors(n)
	if err != nil {
		return zero, err
	}
	result := big.NewInt(1)
	for _, v := range f {
		if v.e == 0 {
			continue
		}
		power, ok := checkedPow(v.p, k)
		if !ok {
			return zero, &OverflowError{Reason: divisorReason}
		}
		term, sum := big.NewInt(1), big.NewInt(1)
		for j := uint32(0); j < v.e; j++ {
			term.Mul(term, power)
			sum.Add(sum, term)
			if sum.BitLen() > 128 {
				return zero, &OverflowError{Reason: divisorReason}
			}
		}
		result.Mul(result, sum)
		if result.BitLen() > 128 {
			return zero, &OverflowError{Reason: divisorReason}
		}
	}
	return fit[T](fromBig(result), divisorReason)
}

func checkedPow(p uint64, k uint32) (*big.Int, bool) {
	r, b := big.NewInt(1), new(big.Int).SetUint64(p)
	for k > 0 {
		if k&1 != 0 {
			r.Mul(r, b)
			if r.BitLen() > 128 {
				return r, false
			}
		}
		k >>= 1
		if k > 0 {
			b.Mul(b, b)
			if b.BitLen() > 128 {
				return b, false
			}
		}
	}
	return r, true
}

// Omega returns the dimensionless number of distinct prime factors; zero n gives ErrInvalidInput named n.
func Omega(n uint64) (uint32, error) {
	f, err := factors(n)
	r := uint32(0)
	for _, v := range f {
		if v.e != 0 {
			r++
		}
	}
	return r, err
}

// BigOmega returns the dimensionless sum of prime exponents; zero n gives ErrInvalidInput named n.
func BigOmega(n uint64) (uint32, error) {
	f, err := factors(n)
	r := uint32(0)
	for _, v := range f {
		r += v.e
	}
	return r, err
}
