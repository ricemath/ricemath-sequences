// Prime fixture replays, strict neighbors, and prefix agreement.
package sequences

import (
	"errors"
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
