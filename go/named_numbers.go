package sequences

import "math/bits"

const namedMax = 200

// I128 is a signed dimensionless integer: -Magnitude when Negative, else Magnitude.
// Magnitude is below 2^127, so the value fits a signed 128-bit integer.
type I128 struct {
	// Negative is true for a value below zero.
	Negative bool
	// Magnitude is the absolute value in units of one.
	Magnitude U128
}

// Fraction is a reduced fraction: the numerator has the sign of the value, the denominator is positive.
type Fraction struct {
	// Numerator is the signed top part, in units of one.
	Numerator I128
	// Denominator is the positive bottom part, in units of one.
	Denominator U128
}

func addCarry(a, b U128) (U128, bool) {
	lo, c := bits.Add64(a.Lo, b.Lo, 0)
	hi, c2 := bits.Add64(a.Hi, b.Hi, c)
	return U128{Hi: hi, Lo: lo}, c2 != 0
}

func mulChecked(a, b U128) (U128, bool) {
	if a.Hi != 0 && b.Hi != 0 {
		return U128{}, false
	}
	if a.Hi == 0 {
		a, b = b, a
	}
	// b.Hi == 0 here; a may have a high word.
	hi0, lo := bits.Mul64(a.Lo, b.Lo)
	hi1, cross := bits.Mul64(a.Hi, b.Lo)
	if hi1 != 0 {
		return U128{}, false
	}
	hi, c := bits.Add64(hi0, cross, 0)
	if c != 0 {
		return U128{}, false
	}
	return U128{Hi: hi, Lo: lo}, true
}

// catalanBinomialSum sums Binomial(top(k), 2k) * Catalan(k) for k = 0..last, with a 129th carry bit.
func catalanBinomialSum(n uint32, plusK bool, last uint32) (U128, bool, error) {
	var sum U128
	carries := 0
	for k := uint32(0); k <= last; k++ {
		top := uint64(n)
		if plusK {
			top += uint64(k)
		}
		b, err := Binomial[U128](top, 2*uint64(k))
		if err != nil {
			return U128{}, false, err
		}
		c, err := Catalan[U128](k)
		if err != nil {
			return U128{}, false, err
		}
		term, ok := mulChecked(b, c)
		if !ok {
			return U128{}, false, &OverflowError{Reason: combinatorialReason}
		}
		var carry bool
		sum, carry = addCarry(sum, term)
		if carry {
			carries++
		}
	}
	if carries > 1 {
		return U128{}, false, &OverflowError{Reason: combinatorialReason}
	}
	return sum, carries == 1, nil
}

func catalanBinomialSumFit[T Uint[T]](n uint32, plusK bool, last uint32) (zero T, err error) {
	if n > namedMax {
		return zero, &OverflowError{Reason: combinatorialReason}
	}
	sum, carry, err := catalanBinomialSum(n, plusK, last)
	if err != nil {
		return zero, err
	}
	if carry {
		return zero, &OverflowError{Reason: combinatorialReason}
	}
	return fit[T](sum, combinatorialReason)
}

// Motzkin returns dimensionless sum_k Binomial(n,2k) Catalan(k): 1, 1, 2, 4, 9, 21, ...
// It returns ErrOverflow if the result does not fit T.
func Motzkin[T Uint[T]](n uint32) (T, error) {
	return catalanBinomialSumFit[T](n, false, n/2)
}

// SchroederLarge returns dimensionless sum_k Binomial(n+k,2k) Catalan(k): 1, 2, 6, 22, 90, ...
// It returns ErrOverflow if the result does not fit T.
func SchroederLarge[T Uint[T]](n uint32) (T, error) {
	return catalanBinomialSumFit[T](n, true, n)
}

// SchroederSmall returns dimensionless half of SchroederLarge for n >= 1, and 1 for n = 0.
// It returns ErrOverflow if the result does not fit T.
func SchroederSmall[T Uint[T]](n uint32) (zero T, err error) {
	if n > namedMax {
		return zero, &OverflowError{Reason: combinatorialReason}
	}
	if n == 0 {
		return fit[T](U128{Lo: 1}, combinatorialReason)
	}
	sum, carry, err := catalanBinomialSum(n, true, n)
	if err != nil {
		return zero, err
	}
	half := U128{Hi: sum.Hi >> 1, Lo: sum.Lo>>1 | sum.Hi<<63}
	if carry {
		half.Hi |= 1 << 63
	}
	return fit[T](half, combinatorialReason)
}

// ZigzagWorkLen returns the count of work entries (not bytes) that Zigzag, Bernoulli and Genocchi
// need for index n: 2 (n + 1).
func ZigzagWorkLen(n uint32) int { return 2 * (int(n) + 1) }

func zigzagU128(n uint32, work []U128) (U128, error) {
	if n > namedMax {
		return U128{}, &OverflowError{Reason: combinatorialReason}
	}
	width := int(n) + 1
	if err := checkLen("work", len(work), 2*width); err != nil {
		return U128{}, err
	}
	prev, cur := work[:width], work[width:2*width]
	prev[0] = U128{Lo: 1}
	for m := 1; m < width; m++ {
		var sum U128
		cur[0] = U128{}
		for j := 1; j < width; j++ {
			if j > m {
				// Entries past the row are unused; keep the previous row's tail well defined.
				cur[j] = U128{}
				continue
			}
			var carry bool
			sum, carry = addCarry(sum, prev[m-j])
			if carry {
				return U128{}, &OverflowError{Reason: combinatorialReason}
			}
			cur[j] = sum
		}
		prev, cur = cur, prev
	}
	return prev[width-1], nil
}

// Zigzag returns dimensionless Euler zigzag number: 1, 1, 1, 2, 5, 16, 61, ...
// work is caller memory with at least ZigzagWorkLen(n) entries; its content is overwritten.
// A short work gives ErrInvalidInput named work; a result that does not fit T gives ErrOverflow.
func Zigzag[T Uint[T]](n uint32, work []U128) (zero T, err error) {
	v, err := zigzagU128(n, work)
	if err != nil {
		return zero, err
	}
	return fit[T](v, combinatorialReason)
}

func signedOf(negative bool, mag U128) (I128, error) {
	if mag.Hi>>63 != 0 {
		return I128{}, &OverflowError{Reason: combinatorialReason}
	}
	return I128{Negative: negative && (mag != U128{}), Magnitude: mag}, nil
}

// Bernoulli returns the dimensionless Bernoulli number B_n as a reduced fraction, B_1 = -1/2.
// work is caller memory with at least ZigzagWorkLen(n) entries. It returns ErrOverflow for
// n >= 64 or an intermediate above 2^128, and ErrInvalidInput named work for a short buffer.
func Bernoulli(n uint32, work []U128) (Fraction, error) {
	switch {
	case n == 0:
		return Fraction{Numerator: I128{Magnitude: U128{Lo: 1}}, Denominator: U128{Lo: 1}}, nil
	case n == 1:
		return Fraction{Numerator: I128{Negative: true, Magnitude: U128{Lo: 1}}, Denominator: U128{Lo: 2}}, nil
	case n%2 == 1:
		return Fraction{Denominator: U128{Lo: 1}}, nil
	case n >= 64:
		return Fraction{}, &OverflowError{Reason: combinatorialReason}
	}
	z, err := zigzagU128(n-1, work)
	if err != nil {
		return Fraction{}, err
	}
	num, ok := mulChecked(z, U128{Lo: uint64(n)})
	if !ok {
		return Fraction{}, &OverflowError{Reason: combinatorialReason}
	}
	p := U128{Lo: 1 << n}
	pm1 := U128{Lo: p.Lo - 1}
	den, ok := mulChecked(p, pm1)
	if !ok {
		return Fraction{}, &OverflowError{Reason: combinatorialReason}
	}
	g := gcd(num, den)
	num, den = fromBig(toBig(num).Quo(toBig(num), toBig(g))), fromBig(toBig(den).Quo(toBig(den), toBig(g)))
	signed, err := signedOf((n/2)%2 == 0, num)
	if err != nil {
		return Fraction{}, err
	}
	return Fraction{Numerator: signed, Denominator: den}, nil
}

// Genocchi returns the dimensionless Genocchi number G_n = 2 (1 - 2^n) B_n: 0, 1, -1, 0, 1, 0, -3, ...
// work is caller memory with at least ZigzagWorkLen(n) entries. It returns ErrOverflow when
// n * Zigzag(n-1) or the result does not fit, and ErrInvalidInput named work for a short buffer.
func Genocchi(n uint32, work []U128) (I128, error) {
	switch {
	case n == 0:
		return I128{}, nil
	case n == 1:
		return I128{Magnitude: U128{Lo: 1}}, nil
	case n%2 == 1:
		return I128{}, nil
	}
	z, err := zigzagU128(n-1, work)
	if err != nil {
		return I128{}, err
	}
	num, ok := mulChecked(z, U128{Lo: uint64(n)})
	if !ok {
		return I128{}, &OverflowError{Reason: combinatorialReason}
	}
	var mag U128
	if n-1 < 128 {
		mag = fromBig(toBig(num).Rsh(toBig(num), uint(n-1)))
	}
	return signedOf((n/2)%2 == 1, mag)
}
