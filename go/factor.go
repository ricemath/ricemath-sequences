package sequences

import (
	"math"
	"math/big"
	"math/bits"
)

// PrimeTest is the answer of IsPrimeU128.
type PrimeTest int

const (
	// Composite means the number is composite (exact).
	Composite PrimeTest = iota
	// Prime means the number is prime (exact; given below 2^64).
	Prime
	// ProbablePrime means the number passed the Baillie-PSW test. No composite that
	// passes is known, but there is no proof.
	ProbablePrime
)

// String returns Composite, Prime or ProbablePrime.
func (t PrimeTest) String() string {
	switch t {
	case Prime:
		return "Prime"
	case ProbablePrime:
		return "ProbablePrime"
	case Composite:
		return "Composite"
	default:
		return "Composite"
	}
}

// PrimePower is a prime P with its exponent E.
type PrimePower struct {
	P uint64
	E uint32
}

// PrimePower128 is a prime P (a probable prime above 2^64) with its exponent E.
type PrimePower128 struct {
	P U128
	E uint32
}

// Factored is the outcome of FactorU128: Count entries were written and Rest is
// the part of n that is not split (1 when the factorization is complete).
type Factored struct {
	Count int
	Rest  U128
}

var wideSmall = [...]uint64{
	2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97,
}

func bigMulMod(a, b, m *big.Int) *big.Int {
	r := new(big.Int).Mul(a, b)
	return r.Mod(r, m)
}

func bigAddMod(a, b, m *big.Int) *big.Int {
	r := new(big.Int).Add(a, b)
	return r.Mod(r, m)
}

func bigSubMod(a, b, m *big.Int) *big.Int {
	r := new(big.Int).Sub(a, b)
	return r.Mod(r, m)
}

func bigHalfMod(x, n *big.Int) *big.Int {
	r := new(big.Int).Set(x)
	if r.Bit(0) == 1 {
		r.Add(r, n)
	}
	return r.Rsh(r, 1)
}

func strongBase2Wide(n *big.Int) bool {
	one := big.NewInt(1)
	nm1 := new(big.Int).Sub(n, one)
	s := nm1.TrailingZeroBits()
	d := new(big.Int).Rsh(nm1, s)
	x := new(big.Int).Exp(big.NewInt(2), d, n)
	if x.Cmp(one) == 0 || x.Cmp(nm1) == 0 {
		return true
	}
	for i := uint(1); i < s; i++ {
		x = bigMulMod(x, x, n)
		if x.Cmp(nm1) == 0 {
			return true
		}
	}
	return false
}

// strongLucasWide is the strong Lucas test with the parameters of Selfridge;
// n is odd and not a square.
func strongLucasWide(n *big.Int) bool {
	d := int64(5)
	for {
		j := big.Jacobi(big.NewInt(d), n)
		if j == -1 {
			break
		}
		if j == 0 {
			return false // n is above 2^64, so the divisor is a proper one
		}
		if d > 0 {
			d = -(d + 2)
		} else {
			d = -d + 2
		}
	}
	dm := new(big.Int).Mod(big.NewInt(d), n)
	qm := new(big.Int).Mod(big.NewInt((1-d)/4), n)
	k := new(big.Int).Add(n, big.NewInt(1))
	s := k.TrailingZeroBits()
	e := new(big.Int).Rsh(k, s)
	u, v, qk := big.NewInt(1), big.NewInt(1), new(big.Int).Set(qm)
	for bit := e.BitLen() - 1; bit > 0; {
		bit--
		u = bigMulMod(u, v, n)
		v = bigSubMod(bigMulMod(v, v, n), bigAddMod(qk, qk, n), n)
		qk = bigMulMod(qk, qk, n)
		if e.Bit(bit) == 1 {
			nu := bigHalfMod(bigAddMod(u, v, n), n)
			nv := bigHalfMod(bigAddMod(bigMulMod(dm, u, n), v, n), n)
			u, v = nu, nv
			qk = bigMulMod(qk, qm, n)
		}
	}
	if u.Sign() == 0 || v.Sign() == 0 {
		return true
	}
	for i := uint(1); i < s; i++ {
		v = bigSubMod(bigMulMod(v, v, n), bigAddMod(qk, qk, n), n)
		qk = bigMulMod(qk, qk, n)
		if v.Sign() == 0 {
			return true
		}
	}
	return false
}

func probablePrimeWide(n *big.Int) bool {
	var r, rem big.Int
	r.Sqrt(n)
	if r.Mul(&r, &r).Cmp(n) == 0 {
		return false
	}
	for _, p := range wideSmall {
		if rem.Mod(n, new(big.Int).SetUint64(p)).Sign() == 0 {
			return false
		}
	}
	return strongBase2Wide(n) && strongLucasWide(n)
}

// IsPrimeU128 tests whether the dimensionless integer n is prime, for every U128.
// Below 2^64 the exact test answers Prime or Composite. Above, the answer is
// Composite (exact) or ProbablePrime (Baillie-PSW: division by small primes, a
// strong test to base 2, a square check, a strong Lucas test with the parameters
// of Selfridge); there is no proof for ProbablePrime. No errors occur.
func IsPrimeU128(n U128) PrimeTest {
	if n.Hi == 0 {
		if isPrime(n.Lo) {
			return Prime
		}
		return Composite
	}
	if probablePrimeWide(toBig(n)) {
		return ProbablePrime
	}
	return Composite
}

// Factor writes the prime factors of the dimensionless integer n to out, ascending,
// as pairs (prime, exponent), and returns the number of pairs; n = 1 gives 0.
// A slice of 15 entries is always enough for a uint64.
// ErrInvalidInput means n = 0 or that out is shorter than the number of primes.
func Factor(n uint64, out []PrimePower) (int, error) {
	if n == 0 {
		return 0, &InvalidInputError{Name: "n", Reason: "n must be at least 1"}
	}
	var f factorBuffer
	length := factor(n, &f)
	if len(out) < length {
		return 0, &InvalidInputError{Name: "out", Reason: "out is shorter than the number of primes"}
	}
	for i := 0; i < length; i++ {
		out[i] = PrimePower{P: f[i].p, E: f[i].e}
	}
	return length, nil
}

type widePower struct {
	p *big.Int
	e uint32
}

func insertWide(list []widePower, p *big.Int, limit int) ([]widePower, error) {
	i := 0
	for i < len(list) {
		c := list[i].p.Cmp(p)
		if c == 0 {
			list[i].e++
			return list, nil
		}
		if c > 0 {
			break
		}
		i++
	}
	if len(list) >= limit {
		return list, &InvalidInputError{Name: "out", Reason: "out is shorter than the number of primes"}
	}
	list = append(list, widePower{})
	copy(list[i+1:], list[i:])
	list[i] = widePower{p: new(big.Int).Set(p), e: 1}
	return list, nil
}

// rhoWide finds a divisor of the odd composite n by the cycle search of Brent;
// nil means steps ran out.
func rhoWide(n *big.Int, steps *uint64) *big.Int {
	one := big.NewInt(1)
	for c := uint64(1); ; c++ {
		cb := new(big.Int).Mod(new(big.Int).SetUint64(c), n)
		f := func(x *big.Int) *big.Int { return bigAddMod(bigMulMod(x, x, n), cb, n) }
		y, q, g := big.NewInt(2), big.NewInt(1), big.NewInt(1)
		x, ys := y, y
		r := uint64(1)
		for g.Cmp(one) == 0 {
			x = y
			for i := uint64(0); i < r; i++ {
				y = f(y)
			}
			for k := uint64(0); k < r && g.Cmp(one) == 0; k += 64 {
				ys = y
				m := min(uint64(64), r-k)
				for i := uint64(0); i < m; i++ {
					if *steps == 0 {
						return nil
					}
					*steps--
					y = f(y)
					diff := new(big.Int).Sub(x, y)
					q = bigMulMod(q, diff.Abs(diff), n)
				}
				g = new(big.Int).GCD(nil, nil, q, n)
			}
			r *= 2
		}
		if g.Cmp(n) == 0 {
			for {
				if *steps == 0 {
					return nil
				}
				*steps--
				ys = f(ys)
				diff := new(big.Int).Sub(x, ys)
				g = new(big.Int).GCD(nil, nil, diff.Abs(diff), n)
				if g.Cmp(one) > 0 {
					break
				}
			}
		}
		if g.Cmp(n) != 0 {
			return g
		}
	}
}

// stripSmall divides the small primes out of m and records them in list.
func stripSmall(m *big.Int, list []widePower, limit int) (*big.Int, []widePower, error) {
	var rem big.Int
	for _, sp := range wideSmall {
		p := new(big.Int).SetUint64(sp)
		for rem.Mod(m, p).Sign() == 0 {
			m = new(big.Int).Div(m, p)
			var err error
			if list, err = insertWide(list, p, limit); err != nil {
				return m, list, err
			}
		}
	}
	return m, list, nil
}

// insertUint64Factors records the factors of v (a 64-bit value) in list.
func insertUint64Factors(list []widePower, v uint64, limit int) ([]widePower, error) {
	var f factorBuffer
	k := factor(v, &f)
	for _, pe := range f[:k] {
		for j := uint32(0); j < pe.e; j++ {
			var err error
			if list, err = insertWide(list, new(big.Int).SetUint64(pe.p), limit); err != nil {
				return list, err
			}
		}
	}
	return list, nil
}

// FactorU128 writes the prime factors of the dimensionless integer n found within
// maxSteps steps of the rho method (one step is one evaluation of x -> x^2 + c;
// trial division and the prime tests are not counted) to out, ascending, as pairs
// (prime, exponent). Factors above 2^64 are probable primes in the sense of
// IsPrimeU128. Count is the number of pairs; Rest is the part of n that is not
// split (1 when complete). A slice of 26 entries is always enough. The start
// values are fixed, so each run gives the same steps.
// ErrInvalidInput means n = 0 or that out is too short.
func FactorU128(n U128, maxSteps uint64, out []PrimePower128) (Factored, error) {
	if n.Hi == 0 && n.Lo == 0 {
		return Factored{}, &InvalidInputError{Name: "n", Reason: "n must be at least 1"}
	}
	var list []widePower
	rest := big.NewInt(1)
	steps := maxSteps
	stack := []*big.Int{toBig(n)}
	one := big.NewInt(1)
	for len(stack) > 0 {
		m := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		var err error
		if m, list, err = stripSmall(m, list, len(out)); err != nil {
			return Factored{}, err
		}
		if m.Cmp(one) == 0 {
			continue
		}
		if m.IsUint64() {
			var err error
			if list, err = insertUint64Factors(list, m.Uint64(), len(out)); err != nil {
				return Factored{}, err
			}
			continue
		}
		if probablePrimeWide(m) {
			var err error
			if list, err = insertWide(list, m, len(out)); err != nil {
				return Factored{}, err
			}
			continue
		}
		r := new(big.Int).Sqrt(m)
		var d *big.Int
		if new(big.Int).Mul(r, r).Cmp(m) == 0 {
			d = r
		} else {
			d = rhoWide(m, &steps)
		}
		if d == nil {
			rest = new(big.Int).Mul(rest, m)
			continue
		}
		stack = append(stack, d, new(big.Int).Div(m, d))
	}
	for i, w := range list {
		out[i] = PrimePower128{P: fromBig(w.p), E: w.e}
	}
	return Factored{Count: len(list), Rest: fromBig(rest)}, nil
}

// Radical returns the product of the different primes of the dimensionless
// integer n; Radical(1) = 1. The result is at most n, so it never overflows.
// ErrInvalidInput means n = 0.
func Radical(n uint64) (uint64, error) {
	var f [maxFactors]PrimePower
	length, err := Factor(n, f[:])
	if err != nil {
		return 0, err
	}
	r := uint64(1)
	for _, pe := range f[:length] {
		r *= pe.P
	}
	return r, nil
}

// lnU64 is the natural logarithm of x >= 1 (series of the atanh form; about 1 ulp).
func lnU64(x uint64) float64 {
	xf := float64(x>>32)*4294967296.0 + float64(x&0xFFFFFFFF)
	b := math.Float64bits(xf)
	e := int(b>>52&0x7ff) - 1023
	m := math.Float64frombits(b&0x000FFFFFFFFFFFFF | 1023<<52)
	if m > math.Sqrt2 {
		m /= 2
		e++
	}
	s := (m - 1) / (m + 1)
	s2 := s * s
	term, sum, k := s, 0.0, 1.0
	for i := 0; i < 16; i++ {
		sum += term / k
		term *= s2
		k += 2
	}
	return float64(e)*math.Ln2 + 2*sum
}

// AbcQuality returns ln c / (ln rad(a) + ln rad(b) + ln rad(c)), a dimensionless
// float64 within a few ulp; a value above 1 is a good triple.
// ErrInvalidInput means a = 0, b = 0, gcd(a, b) > 1 or a + b != c;
// ErrOverflow means a + b does not fit a uint64.
func AbcQuality(a, b, c uint64) (float64, error) {
	if a == 0 {
		return 0, &InvalidInputError{Name: "a", Reason: "a must be at least 1"}
	}
	if b == 0 {
		return 0, &InvalidInputError{Name: "b", Reason: "b must be at least 1"}
	}
	sum, carry := bits.Add64(a, b, 0)
	if carry != 0 {
		return 0, &OverflowError{Reason: "a + b does not fit a u64"}
	}
	if sum != c {
		return 0, &InvalidInputError{Name: "c", Reason: "c must equal a + b"}
	}
	if gcd64(a, b) != 1 {
		return 0, &InvalidInputError{Name: "b", Reason: "a and b must be coprime"}
	}
	ra, err := Radical(a)
	if err != nil {
		return 0, err
	}
	rb, err := Radical(b)
	if err != nil {
		return 0, err
	}
	rc, err := Radical(c)
	if err != nil {
		return 0, err
	}
	return lnU64(c) / (lnU64(ra) + lnU64(rb) + lnU64(rc)), nil
}
