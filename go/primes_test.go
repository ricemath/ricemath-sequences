// Prime fixture replays, strict neighbors, and prefix agreement.
package sequences

import (
	"errors"
	"math/big"
	"math/bits"
	"slices"
	"testing"
)

func TestIsPrimeNextPrimePrevPrimeNthPrimePrimesIntoReplays(t *testing.T) {
	r := replay(t, "is_prime", outputLimit[uint64](), func(c replayCase) (bool, error) { return IsPrime(replayArg[uint64](t, c, 0)), nil })
	t.Logf("is_prime: %+v", r)
	checkReplay(t, r, replayReport{Rows: 215, XRows: 215})
	for _, c := range []struct {
		name       string
		rows, errs int
		f          func(uint64) (uint64, error)
	}{
		{"next_prime", 11, 2, NextPrime}, {"prev_prime", 9, 3, PrevPrime},
	} {
		r = replayUnary(t, c.name, c.f)
		t.Logf("%s: %+v", c.name, r)
		checkReplay(t, r, replayReport{Rows: c.rows, ErrorRows: c.errs})
	}
	r = replay(t, "nth_prime", outputLimit[uint64](), func(c replayCase) (uint64, error) { return NthPrime(replayArg[uint32](t, c, 0)) })
	t.Logf("nth_prime: %+v", r)
	checkReplay(t, r, replayReport{Rows: 8, ErrorRows: 1})
	r = replay(t, "primes_into", outputLimit[[]uint64](), func(c replayCase) ([]uint64, error) {
		out := make([]uint64, replayArg[uint64](t, c, 0))
		PrimesInto(out)
		return out, nil
	})
	t.Logf("primes_into: %+v", r)
	checkReplay(t, r, replayReport{Rows: 4})
}

func TestIsPrimePrefixNeighborsAndTermsAgree(t *testing.T) {
	out := make([]uint64, 1000)
	PrimesInto(out)
	for k, p := range out {
		next, e1 := NextPrime(p - 1)
		prev, e2 := PrevPrime(p + 1)
		nth, e3 := NthPrime(uint32(k + 1))
		require(t, e1 == nil && e2 == nil && e3 == nil && next == p && prev == p && nth == p && (p == 2 || p%2 == 1), "prime %d", k)
		for _, q := range out {
			require(t, !IsPrime(p*q), "composite %d*%d", p, q)
		}
	}
}

func TestNextPrimePrevPrimeNthPrimeBoundariesAreExact(t *testing.T) {
	const last = uint64(18446744073709551557)
	n, err := NextPrime(last - 1)
	require(t, err == nil && n == last, "last prime")
	for _, n := range []uint64{last, ^uint64(0)} {
		_, err = NextPrime(n)
		var e *OverflowError
		require(t, errors.As(err, &e), "overflow %d: %v", n, err)
	}
	for _, n := range []uint64{0, 1, 2} {
		_, err = PrevPrime(n)
		var e *NoValueError
		require(t, errors.As(err, &e), "no value %d: %v", n, err)
	}
	_, err = NthPrime(0)
	var e *InvalidInputError
	require(t, errors.As(err, &e) && e.Name == "n", "invalid n: %v", err)
}

func TestPrimesIntoWalkStartsWithTwoThenOddPrimes(t *testing.T) {
	var empty []uint64
	PrimesInto(empty)
	out := make([]uint64, 20)
	PrimesInto(out)
	want := make([]uint64, 0, 20)
	for n := uint64(2); len(want) < len(out); n++ {
		prime := true
		for d := uint64(2); d <= n/d; d++ {
			if n%d == 0 {
				prime = false
				break
			}
		}
		if prime {
			want = append(want, n)
		}
	}
	require(t, slices.Equal(out, want), "prime walk: %v", out)
}

// oldPrimeWalk is the copy of the trial walk before the sieve.
func oldPrimeWalk(count int) []uint64 {
	out := []uint64{2}
	for n := uint64(3); len(out) < count; n += 2 {
		if isPrime(n) {
			out = append(out, n)
		}
	}
	return out
}

func TestSievePrimesEqualTrialWalk(t *testing.T) {
	want := oldPrimeWalk(20000)
	got := make([]uint64, len(want))
	PrimesInto(got)
	for i := range want {
		if got[i] != want[i] {
			t.Fatalf("prime %d: got %d want %d", i+1, got[i], want[i])
		}
	}
	n, err := NthPrime(20000)
	require(t, err == nil && n == want[19999], "nth prime")
}

// oldPowMod is the copy of the big.Int power before Montgomery.
func oldPowMod(b, e, m uint64) uint64 {
	return new(big.Int).Exp(new(big.Int).SetUint64(b), new(big.Int).SetUint64(e), new(big.Int).SetUint64(m)).Uint64()
}

func TestMontgomeryEqualsBigPower(t *testing.T) {
	x := uint64(88172645463325252)
	for i := 0; i < 3000; i++ {
		x ^= x << 13
		x ^= x >> 7
		x ^= x << 17
		m := x | 1
		if i%3 == 0 {
			m = x >> uint(i%60)
		}
		if m == 0 {
			continue
		}
		b, e := x*0x9E3779B97F4A7C15, x>>3
		if powMod(b, e, m) != oldPowMod(b, e, m) {
			t.Fatalf("powMod(%d,%d,%d)", b, e, m)
		}
	}
	for _, m := range []uint64{1, 3, ^uint64(0), ^uint64(0) - 2} {
		for _, b := range []uint64{0, 1, 2, ^uint64(0)} {
			require(t, powMod(b, 0, m) == oldPowMod(b, 0, m) && powMod(b, 12345, m) == oldPowMod(b, 12345, m), "edge")
		}
	}
}

func BenchmarkPrimesInto100000(b *testing.B) {
	out := make([]uint64, 100000)
	for i := 0; i < b.N; i++ {
		PrimesInto(out)
	}
}

// oldIsPrime is the copy of the primality test before Montgomery (big.Int power).
func oldIsPrime(n uint64) bool {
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
		s := bits.TrailingZeros64(n - 1)
		x := oldPowMod(a, (n-1)>>s, n)
		ok := x == 1 || x == n-1
		for i := 1; i < s && !ok; i++ {
			x = mulMod(x, x, n)
			ok = x == n-1
		}
		if !ok {
			return false
		}
	}
	return true
}

func TestOldAndNewIsPrimeAgree(t *testing.T) {
	for n := uint64(0); n < 20000; n++ {
		if IsPrime(n) != oldIsPrime(n) {
			t.Fatalf("is_prime(%d)", n)
		}
	}
	for n := ^uint64(0) - 20000; n != 0; n++ {
		if IsPrime(n) != oldIsPrime(n) {
			t.Fatalf("is_prime(%d)", n)
		}
	}
}

func BenchmarkOldPrimeWalk100000(b *testing.B) {
	for i := 0; i < b.N; i++ {
		n, c := uint64(3), 1
		for c < 100000 {
			if oldIsPrime(n) {
				c++
			}
			n += 2
		}
	}
}
