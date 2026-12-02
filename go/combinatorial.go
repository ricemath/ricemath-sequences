package sequences

import "math/bits"

const combinatorialReason = "the number does not fit the output type"

// Binomial returns the dimensionless count n!/(k!*(n-k)!), or zero for k > n.
// ErrOverflow means the exact result does not fit T; no input is invalid.
func Binomial[T Uint[T]](n, k uint64) (T, error) {
	if k > n {
		return fit[T](U128{}, combinatorialReason)
	}
	k = min(k, n-k)
	r := U128{Lo: 1}
	for i := uint64(1); i <= k; i++ {
		next, ok := checkedMulDiv(r, U128{Lo: n - k + i}, U128{Lo: i})
		if !ok {
			var zero T
			return zero, &OverflowError{Reason: combinatorialReason}
		}
		r = next
	}
	return fit[T](r, combinatorialReason)
}

// Catalan returns the dimensionless count C(2*n,n)/(n+1).
// ErrOverflow means the exact result does not fit T; no input is invalid.
func Catalan[T Uint[T]](n uint32) (T, error) {
	if n > 1000 {
		var zero T
		return zero, &OverflowError{Reason: combinatorialReason}
	}
	c := U128{Lo: 1}
	for m := uint64(1); m <= uint64(n); m++ {
		next, ok := checkedMulDiv(c, U128{Lo: 4*m - 2}, U128{Lo: m + 1})
		if !ok {
			var zero T
			return zero, &OverflowError{Reason: combinatorialReason}
		}
		c = next
	}
	return fit[T](c, combinatorialReason)
}

// Bell returns the dimensionless count sum_k S2(n,k) of set partitions.
// ErrOverflow means the exact result does not fit T; no input is invalid.
func Bell[T Uint[T]](n uint32) (T, error) {
	if n >= 64 {
		var zero T
		return zero, &OverflowError{Reason: combinatorialReason}
	}
	var row [64]U128
	row[0] = U128{Lo: 1}
	last := row[0]
	for m := uint32(1); m < n; m++ {
		left := last
		for j := uint32(0); j < m; j++ {
			above := row[j]
			row[j] = left
			next, ok := combinatorialStep(above, left, 1)
			if !ok {
				var zero T
				return zero, &OverflowError{Reason: combinatorialReason}
			}
			left = next
		}
		row[m], last = left, left
	}
	return fit[T](last, combinatorialReason)
}

// Stirling2 returns dimensionless S2(n,k), the count of k nonempty set parts.
// The recurrence is S2(n,k) = k*S2(n-1,k)+S2(n-1,k-1).
// ErrInvalidInput named n for n > 65535 precedes special cases; ErrOverflow
// means the exact result does not fit T. For valid n, k > n returns zero.
func Stirling2[T Uint[T]](n, k uint32) (T, error) { return stirlingResult[T](n, k, false) }

// Stirling1 returns dimensionless unsigned c(n,k), counting k permutation cycles.
// The recurrence is c(n,k) = (n-1)*c(n-1,k)+c(n-1,k-1).
// ErrInvalidInput named n for n > 65535 precedes special cases; ErrOverflow
// means the exact result does not fit T. For valid n, k > n returns zero.
func Stirling1[T Uint[T]](n, k uint32) (T, error) { return stirlingResult[T](n, k, true) }

func stirlingResult[T Uint[T]](n, k uint32, first bool) (T, error) {
	v, err := stirlingBand(n, k, first)
	if err != nil {
		var zero T
		return zero, err
	}
	return fit[T](v, combinatorialReason)
}

func stirlingBand(n, k uint32, first bool) (U128, error) {
	if n > 65535 {
		return U128{}, &InvalidInputError{Name: "n", Reason: "must be at most 65535"}
	}
	if k > n {
		return U128{}, nil
	}
	if k == 0 {
		if n == 0 {
			return U128{Lo: 1}, nil
		}
		return U128{}, nil
	}
	if !first && k == 1 {
		return U128{Lo: 1}, nil
	}
	width, limit := n-k, uint32(128)
	if first {
		limit = 35
	}
	if width >= limit {
		return U128{}, &OverflowError{Reason: combinatorialReason}
	}
	var work [128]U128
	result := U128{Lo: 1}
	for j := uint32(1); j <= k; j++ {
		previous := U128{Lo: 1}
		for d := uint32(1); d <= width; d++ {
			coefficient := uint64(j)
			if first {
				coefficient += uint64(d) - 1
			}
			next, ok := combinatorialStep(work[d-1], previous, coefficient)
			if !ok {
				return U128{}, &OverflowError{Reason: combinatorialReason}
			}
			work[d-1], previous = next, next
		}
		result = previous
	}
	return result, nil
}

// Compute a + b*c, checking the product before the sum, as in the Rust band.
func combinatorialStep(a, b U128, c uint64) (U128, bool) {
	hi, lo := bits.Mul64(b.Lo, c)
	excess, upper := bits.Mul64(b.Hi, c)
	hi, carry := bits.Add64(hi, upper, 0)
	if excess != 0 || carry != 0 {
		return U128{}, false
	}
	lo, carry = bits.Add64(a.Lo, lo, 0)
	hi, carry = bits.Add64(a.Hi, hi, carry)
	return U128{Hi: hi, Lo: lo}, carry == 0
}
