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

func gcd64(a, b uint64) uint64 { return gcd(U128{Lo: a}, U128{Lo: b}).Lo }
func gcd(a, b U128) U128       { return fromBig(new(big.Int).GCD(nil, nil, toBig(a), toBig(b))) }
func isqrt(n U128) U128        { return fromBig(new(big.Int).Sqrt(toBig(n))) }
func mulMod(a, b, m uint64) uint64 {
	hi, lo := bits.Mul64(a, b)
	_, r := bits.Div64(hi%m, lo, m)
	return r
}

func powMod(b, e, m uint64) uint64 {
	return new(big.Int).Exp(new(big.Int).SetUint64(b), new(big.Int).SetUint64(e), new(big.Int).SetUint64(m)).Uint64()
}

func checkedMulDiv(a, b, c U128) (U128, bool) {
	x, y, z := toBig(a), toBig(b), toBig(c)
	g := new(big.Int).GCD(nil, nil, x, z)
	if g.Sign() == 0 || z.Sign() == 0 {
		return U128{}, false
	}
	x.Quo(x, g)
	z.Quo(z, g)
	return bounded(x.Mul(x, y.Quo(y, z)))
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
	for d := uint64(2); d < 1000 && d*d <= n; d += 1 + d%2 {
		e := uint32(0)
		for n%d == 0 {
			n /= d
			e++
		}
		if e > 0 {
			pushFactor(out, &length, d, e)
		}
	}
	splitFactor(n, out, &length)
	return length
}

func splitFactor(n uint64, out *factorBuffer, length *int) {
	if n == 1 {
		return
	}
	if isPrime(n) {
		pushFactor(out, length, n, 1)
		return
	}
	r := isqrt(U128{Lo: n}).Lo
	if r*r != n {
		r = rhoDivisor(n)
	}
	splitFactor(r, out, length)
	splitFactor(n/r, out, length)
}
