package sequences

import "math/big"

const elementaryReason = "the term does not fit the output type"

// Factorial returns dimensionless n! = product(1..n), with 0! = 1.
// ErrOverflow means the result exceeds T; every uint32 index is valid.
func Factorial[T Uint[T]](n uint32) (T, error) {
	return elementaryProduct[T](n, 2, 1, false)
}

// DoubleFactorial returns dimensionless n!! = n*(n-2)*..., with 0!! = 1.
// ErrOverflow means the result exceeds T; every uint32 index is valid.
func DoubleFactorial[T Uint[T]](n uint32) (T, error) {
	return elementaryProduct[T](n, 2-n%2, 2, false)
}

// Subfactorial returns dimensionless !n = n*!(n-1)+(-1)^n, with !0 = 1.
// ErrOverflow means the result exceeds T; every uint32 index is valid.
func Subfactorial[T Uint[T]](n uint32) (T, error) {
	return elementaryProduct[T](n, 1, 1, true)
}

func elementaryProduct[T Uint[T]](n, start, step uint32, derange bool) (zero T, err error) {
	value := U128{Lo: 1}
	for k := uint64(start); k <= uint64(n); k += uint64(step) {
		product, ok := bounded(new(big.Int).Mul(toBig(value), new(big.Int).SetUint64(k)))
		if !ok {
			return zero, &OverflowError{Reason: elementaryReason}
		}
		if derange {
			delta := int64(1)
			if k%2 != 0 {
				delta = -1
			}
			product, ok = bounded(new(big.Int).Add(toBig(product), big.NewInt(delta)))
			if !ok {
				return zero, &OverflowError{Reason: elementaryReason}
			}
		}
		value = product
	}
	return fit[T](value, elementaryReason)
}

func checkSides(s uint32) error {
	if s < 3 {
		return &InvalidInputError{Name: "s", Reason: "must be at least 3"}
	}
	return nil
}

// Polygonal returns dimensionless P(s,n)=n+(s-2)*C(n,2).
// ErrInvalidInput named s for s < 3 precedes ErrOverflow when the result exceeds T.
func Polygonal[T Uint[T]](s uint32, n uint64) (T, error) {
	return elementaryFigurate[T](s, n, false)
}

// Pyramidal returns dimensionless sum(P(s,i), i=0..n)=C(n+1,2)+(s-2)*C(n+1,3).
// ErrInvalidInput named s for s < 3 precedes ErrOverflow when the result exceeds T.
func Pyramidal[T Uint[T]](s uint32, n uint64) (T, error) {
	return elementaryFigurate[T](s, n, true)
}

func elementaryFigurate[T Uint[T]](s uint32, n uint64, pyramid bool) (zero T, err error) {
	if err = checkSides(s); err != nil {
		return zero, err
	}
	a := new(big.Int).SetUint64(n)
	base := U128{Lo: n}
	pairs := new(big.Int).Mul(a, new(big.Int).Sub(a, big.NewInt(1)))
	pairs.Quo(pairs, big.NewInt(2))
	if pyramid {
		// These exact quotients equal the reduced products; each factor is nonnegative.
		plus := new(big.Int).Add(a, big.NewInt(1))
		base, _ = bounded(new(big.Int).Quo(new(big.Int).Mul(a, plus), big.NewInt(2)))
		pairs.Mul(pairs, plus).Quo(pairs, big.NewInt(3))
	}
	multiple, ok := bounded(pairs)
	if !ok {
		return zero, &OverflowError{Reason: elementaryReason}
	}
	sum, ok := combinatorialStep(base, multiple, uint64(s-2))
	if !ok {
		return zero, &OverflowError{Reason: elementaryReason}
	}
	return fit[T](sum, elementaryReason)
}

// PolygonalIndex returns the dimensionless index n with P(s,n)=x, or nil for a nonmember.
// It solves the quadratic using an exact square root; zero has index zero.
// ErrInvalidInput named s for s < 3 is the only error.
func PolygonalIndex(s uint32, x uint64) (*uint64, error) {
	if err := checkSides(s); err != nil {
		return nil, err
	}
	if x == 0 {
		n := uint64(0)
		return &n, nil
	}
	offset := big.NewInt(int64(s) - 4)
	d := new(big.Int).Mul(offset, offset)
	term := new(big.Int).Mul(new(big.Int).SetUint64(uint64(s-2)), new(big.Int).SetUint64(x))
	term.Mul(term, big.NewInt(8))
	d.Add(d, term)
	root := toBig(isqrt(fromBig(d)))
	if new(big.Int).Mul(root, root).Cmp(d) != 0 {
		return nil, nil
	}
	numerator := new(big.Int).Add(root, offset)
	denominator := new(big.Int).SetUint64(2 * uint64(s-2))
	q, r := new(big.Int), new(big.Int)
	q.QuoRem(numerator, denominator, r)
	if r.Sign() != 0 || !q.IsUint64() {
		return nil, nil
	}
	n := q.Uint64()
	return &n, nil
}
