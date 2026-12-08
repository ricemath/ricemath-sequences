// Fixture replays and independent identities for multiplicative functions.
package sequences

import (
	"errors"
	"testing"
)

func TestArithmeticReplays(t *testing.T) {
	cases := []struct {
		name string
		run  func(*testing.T) replayReport
		want replayReport
	}{
		{"Totient", func(t *testing.T) replayReport { return replayUnary(t, "totient", Totient) }, replayReport{Rows: 114, ErrorRows: 1, XRows: 113}},
		{"Mobius", func(t *testing.T) replayReport { return replayUnary(t, "mobius", Mobius) }, replayReport{Rows: 114, ErrorRows: 1, XRows: 113}},
		{"DivisorCount", func(t *testing.T) replayReport { return replayUnary(t, "divisor_count", DivisorCount) }, replayReport{Rows: 114, ErrorRows: 1, XRows: 113}},
		{"Omega", func(t *testing.T) replayReport { return replayUnary(t, "omega", Omega) }, replayReport{Rows: 114, ErrorRows: 1}},
		{"BigOmega", func(t *testing.T) replayReport { return replayUnary(t, "big_omega", BigOmega) }, replayReport{Rows: 114, ErrorRows: 1}},
		{"DivisorSigma64", func(t *testing.T) replayReport { return replaySigma(t, DivisorSigma[U64]) }, replayReport{Rows: 220, ErrorRows: 31, TypeOverflowRows: 15, XRows: 174}},
		{"DivisorSigma128", func(t *testing.T) replayReport { return replaySigma(t, DivisorSigma[U128]) }, replayReport{Rows: 220, ErrorRows: 31, XRows: 189}},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) { checkReplay(t, c.run(t), c.want) })
	}
}

func checkReplay(t *testing.T, got, want replayReport) {
	t.Helper()
	t.Logf("replay: %+v", got)
	require(t, !replayCounts || got == want, "report = %+v, want %+v", got, want)
}

func value[T comparable](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

func TestDivisorIdentities(t *testing.T) {
	for n := uint64(1); n < 500; n++ {
		var phi uint64
		var mu int64
		for d := uint64(1); d <= n; d++ {
			if n%d == 0 {
				phi += value(Totient(d))
				mu += int64(value(Mobius(d)))
			}
		}
		want := int64(0)
		if n == 1 {
			want = 1
		}
		require(t, phi == n && mu == want && uint64(value(DivisorSigma[U64](0, n))) == value(DivisorCount(n)) && value(Omega(n)) <= value(BigOmega(n)), "divisor identity at %d", n)
	}
}

func TestCoprimeMultiplicativity(t *testing.T) {
	for m := uint64(1); m < 100; m++ {
		for n := uint64(1); n < 100; n++ {
			if gcd64(m, n) != 1 {
				continue
			}
			require(t, value(Totient(m*n)) == value(Totient(m))*value(Totient(n)) && value(Mobius(m*n)) == value(Mobius(m))*value(Mobius(n)) && value(DivisorCount(m*n)) == value(DivisorCount(m))*value(DivisorCount(n)), "multiplicativity at %d,%d", m, n)
			a, b := value(DivisorSigma[U128](1, m)), value(DivisorSigma[U128](1, n))
			require(t, value(DivisorSigma[U128](1, m*n)) == fromBig(toBig(a).Mul(toBig(a), toBig(b))), "sigma multiplicativity at %d,%d", m, n)
		}
	}
}

func TestZeroIsInvalidN(t *testing.T) {
	for _, err := range []error{resultError(Totient(0)), resultError(Mobius(0)), resultError(DivisorCount(0)), resultError(DivisorSigma[U64](0, 0)), resultError(DivisorSigma[U128](^uint32(0), 0)), resultError(Omega(0)), resultError(BigOmega(0))} {
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == "n", "invalid n: %v", err)
	}
}
func resultError[T any](_ T, err error) error { return err }

func TestFactorBufferHasEmptyIdentityAndSortedFactors(t *testing.T) {
	_, err := factors(0)
	require(t, err != nil, "accepted zero")
	f, err := factors(1)
	require(t, err == nil && f == (factorBuffer{}), "identity: %v %v", f, err)
	f, err = factors(12)
	require(t, err == nil && f[0] == (primePower{2, 2}) && f[1] == (primePower{3, 1}) && f[2] == (primePower{}), "sorted buffer: %v %v", f, err)
}
