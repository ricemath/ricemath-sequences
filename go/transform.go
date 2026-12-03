package sequences

import "math/big"

const transformReason = "a term or a partial sum does not fit i128"

func transformCheck(n *big.Int) error {
	if eulerCheck(n) != nil {
		return &OverflowError{Reason: transformReason}
	}
	return nil
}

func transformMu(m int) int8 {
	rest, sign := m, int8(1)
	for factor := 2; factor <= rest/factor; factor++ {
		if rest%factor == 0 {
			rest /= factor
			if rest%factor == 0 {
				return 0
			}
			sign = -sign
		}
	}
	if rest > 1 {
		return -sign
	}
	return sign
}

func transformNextBinomial(coeff *big.Int, n, k int) (*big.Int, error) {
	numer := fromBig(big.NewInt(int64(n - k)))
	denom := fromBig(big.NewInt(int64(k + 1)))
	v, ok := checkedMulDiv(fromBig(coeff), numer, denom)
	if !ok {
		return nil, &OverflowError{Reason: transformReason}
	}
	return toBig(v), nil
}

// Keep multiplication, negation, and addition as separately checked signed steps.
func transformAddTerm(sum, coeff, value *big.Int, negate bool) (*big.Int, error) {
	if err := transformCheck(coeff); err != nil {
		return nil, err
	}
	term := new(big.Int).Mul(coeff, value)
	if err := transformCheck(term); err != nil {
		return nil, err
	}
	if negate {
		term.Neg(term)
		if err := transformCheck(term); err != nil {
			return nil, err
		}
	}
	result := new(big.Int).Add(sum, term)
	return result, transformCheck(result)
}

func transformAddMuTerm(sum, value *big.Int, sign int8) (*big.Int, error) {
	if sign == 0 {
		return new(big.Int).Set(sum), nil
	}
	term := new(big.Int).Set(value)
	if sign < 0 {
		term.Neg(term)
		if err := transformCheck(term); err != nil {
			return nil, err
		}
	}
	result := new(big.Int).Add(sum, term)
	return result, transformCheck(result)
}

func writeBinomial(a, out []big.Int, negateOdd bool) error {
	if len(a) > 128 {
		return &InvalidInputError{Name: "a", Reason: "more than 128 terms"}
	}
	if err := checkLen("out", len(out), len(a)); err != nil {
		return err
	}
	for n := range a {
		sum, coeff := new(big.Int), big.NewInt(1)
		for k := 0; k <= n; k++ {
			var err error
			sum, err = transformAddTerm(sum, coeff, &a[k], negateOdd && (n-k)%2 == 1)
			if err != nil {
				return err
			}
			if k < n {
				coeff, err = transformNextBinomial(coeff, n, k)
				if err != nil {
					return err
				}
			}
		}
		out[n].Set(sum)
	}
	return nil
}

func writeOverDivisors(a, out []big.Int, applyMu bool) error {
	if err := checkLen("out", len(out), len(a)); err != nil {
		return err
	}
	for index := range a {
		n, sum := index+1, new(big.Int)
		for d := 1; d <= n; d++ {
			if n%d != 0 {
				continue
			}
			sign := int8(1)
			if applyMu {
				sign = transformMu(n / d)
			}
			var err error
			sum, err = transformAddMuTerm(sum, &a[d-1], sign)
			if err != nil {
				return err
			}
		}
		out[index].Set(sum)
	}
	return nil
}

// BinomialTransform writes dimensionless b_n = sum C(n,k)*a_k, k ascending from 0 to n.
// Signed 128-bit integers use big.Int. ErrInvalidInput checks len(a) <= 128,
// then out length (names a, out). ErrOverflow marks the first product or sum
// outside i128. Only out[:len(a)] changes; input and output must be disjoint.
func BinomialTransform(a, out []big.Int) error { return writeBinomial(a, out, false) }

// InverseBinomialTransform writes dimensionless b_n = sum (-1)^(n-k)*C(n,k)*a_k.
// Signed 128-bit integers use big.Int. ErrInvalidInput checks len(a) <= 128,
// then out length (names a, out). ErrOverflow marks the first product, negation,
// or sum outside i128, in ascending k order. Slices must be disjoint; the tail stays unchanged.
func InverseBinomialTransform(a, out []big.Int) error { return writeBinomial(a, out, true) }

// MobiusTransform writes dimensionless b_n = sum_{d|n} mu(n/d)*a_d, d ascending.
// Signed 128-bit integers use big.Int; a[0] is a_1. ErrInvalidInput names out
// when too short. ErrOverflow marks the first negation or sum outside i128;
// mu=0 skips the term. Slices must be disjoint; only out[:len(a)] changes.
func MobiusTransform(a, out []big.Int) error { return writeOverDivisors(a, out, true) }

// InverseMobiusTransform writes dimensionless b_n = sum_{d|n} a_d, d ascending.
// Signed 128-bit integers use big.Int; a[0] is a_1. ErrInvalidInput names out
// when too short. ErrOverflow marks the first sum outside i128.
// Slices must be disjoint; only out[:len(a)] changes.
func InverseMobiusTransform(a, out []big.Int) error { return writeOverDivisors(a, out, false) }
