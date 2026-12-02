package sequences

import (
	"math/big"
	"math/bits"
)

var smallPrimes = [...]uint64{2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47}

const maxFactors = 15

type (
	primePower struct {
		p uint64
		e uint32
	}
	factorBuffer [maxFactors]primePower
)

func toBig(v U128) *big.Int {
	return new(big.Int).Or(new(big.Int).Lsh(new(big.Int).SetUint64(v.Hi), 64), new(big.Int).SetUint64(v.Lo))
}

func fromBig(v *big.Int) U128 {
	return U128{Hi: new(big.Int).Rsh(new(big.Int).Set(v), 64).Uint64(), Lo: v.Uint64()}
}

func gcd64(a, b uint64) uint64 {
	if a == 0 {
		return b
	}
	if b == 0 {
		return a
	}
	shift := bits.TrailingZeros64(a | b)
	a >>= bits.TrailingZeros64(a)
	for b != 0 {
		b >>= bits.TrailingZeros64(b)
		if a > b {
			a, b = b, a
		}
		b -= a
	}
	return a << shift
}

func gcd(a, b U128) U128 {
	x, y := toBig(a), toBig(b)
	if x.Sign() == 0 {
		return b
	}
	if y.Sign() == 0 {
		return a
	}
	shift := min(x.TrailingZeroBits(), y.TrailingZeroBits())
	x.Rsh(x, x.TrailingZeroBits())
	for y.Sign() != 0 {
		y.Rsh(y, y.TrailingZeroBits())
		if x.Cmp(y) > 0 {
			x, y = y, x
		}
		y.Sub(y, x)
	}
	return fromBig(x.Lsh(x, shift))
}
func isqrt(n U128) U128 { return fromBig(new(big.Int).Sqrt(toBig(n))) }
func mulMod(a, b, m uint64) uint64 {
	hi, lo := bits.Mul64(a, b)
	_, r := bits.Div64(hi%m, lo, m)
	return r
}

func powMod(b, e, m uint64) uint64 {
	base, r := b%m, 1%m
	for e > 0 {
		if e&1 == 1 {
			r = mulMod(r, base, m)
		}
		base = mulMod(base, base, m)
		e >>= 1
	}
	return r
}

func checkedMulDiv(a, b, c U128) (U128, bool) {
	g := toBig(gcd(a, c))
	if g.Sign() == 0 {
		return U128{}, false
	}
	x, z := toBig(a).Quo(toBig(a), g), toBig(c).Quo(toBig(c), g)
	if z.Sign() == 0 {
		return U128{}, false
	}
	return bounded(x.Mul(x, toBig(b).Quo(toBig(b), z)))
}
func bounded(n *big.Int) (U128, bool) { return fromBig(n), n.Sign() >= 0 && n.BitLen() <= 128 }
func strongProbablePrime(n, a uint64) bool {
	s := bits.TrailingZeros64(n - 1)
	x := powMod(a, (n-1)>>s, n)
	if x == 1 || x == n-1 {
		return true
	}
	for i := 1; i < s; i++ {
		x = mulMod(x, x, n)
		if x == n-1 {
			return true
		}
	}
	return false
}

func isPrime(n uint64) bool {
	if n < 2 {
		return false
	}
	for _, p := range smallPrimes {
		if n == p {
			return true
		}
		if n%p == 0 {
			return false
		}
	}
	if n < 49*49 {
		return true
	}
	for _, a := range smallPrimes[:12] {
		if !strongProbablePrime(n, a) {
			return false
		}
	}
	return true
}

func rhoDivisor(n uint64) uint64 {
	for c := uint64(1); ; c++ {
		f := func(x uint64) uint64 {
			v := mulMod(x, x, n)
			if v >= n-c {
				return v - (n - c)
			}
			return uint64(v+c) % n
		}
		y, r, q, g := uint64(2), uint64(1), uint64(1), uint64(1)
		x, ys := y, y
		for g == 1 {
			x = y
			for i := uint64(0); i < r; i++ {
				y = f(y)
			}
			for k := uint64(0); k < r && g == 1; k += 128 {
				ys = y
				for i := uint64(0); i < min(128, r-k); i++ {
					y = f(y)
					q = mulMod(q, absDiff(x, y), n)
				}
				g = gcd64(q, n)
			}
			r *= 2
		}
		if g == n {
			for {
				ys = f(ys)
				g = gcd64(absDiff(x, ys), n)
				if g > 1 {
					break
				}
			}
		}
		if g != n {
			return g
		}
	}
}

func absDiff(a, b uint64) uint64 {
	if a < b {
		return b - a
	}
	return a - b
}

func pushFactor(out *factorBuffer, length *int, p uint64, e uint32) {
	i := 0
	for i < *length && out[i].p < p {
		i++
	}
	if i < *length && out[i].p == p {
		out[i].e += e
		return
	}
	copy(out[i+1:], out[i:*length])
	out[i] = primePower{p, e}
	*length++
}

func factor(n uint64, out *factorBuffer) int {
	length := 0
	if n < 2 {
		return 0
	}
	tz := bits.TrailingZeros64(n)
	if tz > 0 && tz < 64 {
		pushFactor(out, &length, 2, uint32(tz))
		n >>= tz
	}
	d := uint64(3)
	for d < 1000 && d*d <= n {
		e := uint32(0)
		for n%d == 0 {
			n /= d
			e++
		}
		if e > 0 {
			pushFactor(out, &length, d, e)
		}
		d += 2
	}
	if n == 1 {
		return length
	}
	if d*d > n {
		pushFactor(out, &length, n, 1)
		return length
	}
	stack := [8]uint64{n}
	top := 1
	for top > 0 {
		top--
		m := stack[top]
		if m == 1 {
			continue
		}
		if isPrime(m) {
			pushFactor(out, &length, m, 1)
			continue
		}
		r := isqrt(U128{Lo: m}).Lo
		g := r
		if r*r != m {
			g = rhoDivisor(m)
		}
		stack[top], stack[top+1] = g, m/g
		top += 2
	}
	return length
}
