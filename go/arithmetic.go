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

// foldFactors validates n once and visits its nonzero prime powers in ascending order.
func foldFactors[R any](n uint64, r R, step func(R, uint64, uint32) R) (R, error) {
	f, err := factors(n)
	for _, v := range f {
		if v.e != 0 {
			r = step(r, v.p, v.e)
		}
	}
	return r, err
}

// Totient returns dimensionless product p^(e-1)*(p-1); zero n gives ErrInvalidInput named n.
func Totient(n uint64) (uint64, error) { return foldFactors(n, uint64(1), totientTerm) }
func totientTerm(r, p uint64, e uint32) uint64 {
	term := p - 1
	for j := uint32(1); j < e; j++ {
		term *= p
	}
	return r * term
}

// Mobius returns dimensionless square-free sign (-1)^omega, or zero; zero n gives ErrInvalidInput named n.
func Mobius(n uint64) (int8, error) { return foldFactors(n, int8(1), mobiusTerm) }
func mobiusTerm(r int8, _ uint64, e uint32) int8 {
	if e > 1 {
		return 0
	}
	return -r
}

// DivisorCount returns dimensionless product (e+1); zero n gives ErrInvalidInput named n.
func DivisorCount(n uint64) (uint64, error) {
	return foldFactors(n, uint64(1), func(r, _ uint64, e uint32) uint64 { return r * (uint64(e) + 1) })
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

// Omega returns the dimensionless distinct prime count; zero n gives ErrInvalidInput named n.
func Omega(n uint64) (uint32, error) {
	return foldFactors(n, uint32(0), func(r uint32, _ uint64, _ uint32) uint32 { return r + 1 })
}

// BigOmega returns the dimensionless sum of prime exponents; zero n gives ErrInvalidInput named n.
func BigOmega(n uint64) (uint32, error) {
	return foldFactors(n, uint32(0), func(r uint32, _ uint64, e uint32) uint32 { return r + e })
}
