package sequences

import "math/big"

const fibonacciReason = "the term does not fit the output type"

func fibonacciTerm(a, b U128, n uint32) (U128, bool) {
	if n == 0 {
		return a, true
	}
	for k := uint32(1); k < n; k++ {
		c, ok := bounded(new(big.Int).Add(toBig(a), toBig(b)))
		if !ok {
			return U128{}, false
		}
		a, b = b, c
	}
	return b, true
}

func fibonacciValue[T Uint[T]](a, b U128, n uint32) (zero T, err error) {
	term, ok := fibonacciTerm(a, b, n)
	if !ok {
		return zero, &OverflowError{Reason: fibonacciReason}
	}
	return fit[T](term, fibonacciReason)
}

// Fibonacci returns dimensionless F(n), where F(0)=0, F(1)=1 and F(n)=F(n-1)+F(n-2).
// ErrOverflow means F(n) exceeds T; every uint32 index is valid.
func Fibonacci[T Uint[T]](n uint32) (T, error) { return fibonacciValue[T](U128{}, U128{Lo: 1}, n) }

// Lucas returns dimensionless L(n), where L(0)=2, L(1)=1 and L(n)=L(n-1)+L(n-2).
// ErrOverflow means L(n) exceeds T; every uint32 index is valid.
func Lucas[T Uint[T]](n uint32) (T, error) { return fibonacciValue[T](U128{Lo: 2}, U128{Lo: 1}, n) }

// FibonacciInto fills out with dimensionless F(0)..F(len(out)-1); an empty slice succeeds.
// ErrOverflow means a term exceeds T; contents after an error are unspecified.
func FibonacciInto[T Uint[T]](out []T) error {
	a, b := U128{}, U128{Lo: 1}
	aOK, bOK := true, true
	for i := range out {
		if !aOK {
			return &OverflowError{Reason: fibonacciReason}
		}
		v, err := fit[T](a, fibonacciReason)
		if err != nil {
			return err
		}
		out[i] = v
		c, ok := bounded(new(big.Int).Add(toBig(a), toBig(b)))
		ok = ok && aOK && bOK
		a, b, aOK, bOK = b, c, bOK, ok
	}
	return nil
}

// FibonacciIndex returns the dimensionless index n with F(n)=x, or nil for a nonmember.
// One returns index 1; zero returns index 0. It has no error cases.
func FibonacciIndex(x U128) *uint32 {
	a, b, n := U128{}, U128{Lo: 1}, uint32(0)
	for {
		if a == x {
			return &n
		}
		if toBig(a).Cmp(toBig(x)) > 0 {
			return nil
		}
		c, ok := bounded(new(big.Int).Add(toBig(a), toBig(b)))
		a = b
		n++
		if !ok {
			if a == x {
				return &n
			}
			return nil
		}
		b = c
	}
}
