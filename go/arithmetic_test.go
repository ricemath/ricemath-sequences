// Fixture replays and independent identities for multiplicative functions.
package sequences

import (
	"errors"
	"testing"
)

func TestTotientReplays(t *testing.T) {
	checkReplay(t, replayUnary(t, "totient", Totient), replayReport{Rows: 114, ErrorRows: 1, XRows: 113})
}

func TestMobiusReplays(t *testing.T) {
	checkReplay(t, replayUnary(t, "mobius", Mobius), replayReport{Rows: 114, ErrorRows: 1, XRows: 113})
}

func TestDivisorCountReplays(t *testing.T) {
	checkReplay(t, replayUnary(t, "divisor_count", DivisorCount), replayReport{Rows: 114, ErrorRows: 1, XRows: 113})
}

func TestOmegaReplays(t *testing.T) {
	checkReplay(t, replayUnary(t, "omega", Omega), replayReport{Rows: 114, ErrorRows: 1})
}

func TestBigOmegaReplays(t *testing.T) {
	checkReplay(t, replayUnary(t, "big_omega", BigOmega), replayReport{Rows: 114, ErrorRows: 1})
}

func TestDivisorSigmaReplays(t *testing.T) {
	checkReplay(t, replaySigma(t, DivisorSigma[U64]), replayReport{Rows: 220, ErrorRows: 31, TypeOverflowRows: 15, XRows: 174})
	checkReplay(t, replaySigma(t, DivisorSigma[U128]), replayReport{Rows: 220, ErrorRows: 31, XRows: 189})
}

func checkReplay(t *testing.T, got, want replayReport) {
	t.Helper()
	t.Logf("replay: %+v", got)
	if got != want {
		t.Fatalf("report = %+v, want %+v", got, want)
	}
}

func must[T comparable](t *testing.T, v T, err error) T {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return v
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
		if phi != n || mu != want || uint64(value(DivisorSigma[U64](0, n))) != value(DivisorCount(n)) || value(Omega(n)) > value(BigOmega(n)) {
			t.Fatalf("divisor identity at %d", n)
		}
	}
}

func TestCoprimeMultiplicativity(t *testing.T) {
	for m := uint64(1); m < 100; m++ {
		for n := uint64(1); n < 100; n++ {
			if gcd64(m, n) != 1 {
				continue
			}
			if value(Totient(m*n)) != value(Totient(m))*value(Totient(n)) || value(Mobius(m*n)) != value(Mobius(m))*value(Mobius(n)) || value(DivisorCount(m*n)) != value(DivisorCount(m))*value(DivisorCount(n)) {
				t.Fatalf("multiplicativity at %d,%d", m, n)
			}
			a, b := value(DivisorSigma[U128](1, m)), value(DivisorSigma[U128](1, n))
			if value(DivisorSigma[U128](1, m*n)) != fromBig(toBig(a).Mul(toBig(a), toBig(b))) {
				t.Fatalf("sigma multiplicativity at %d,%d", m, n)
			}
		}
	}
}

func TestZeroIsInvalidN(t *testing.T) {
	_, a := Totient(0)
	_, b := Mobius(0)
	_, c := DivisorCount(0)
	_, d := DivisorSigma[U64](0, 0)
	_, e := DivisorSigma[U128](^uint32(0), 0)
	_, f := Omega(0)
	_, g := BigOmega(0)
	for _, err := range []error{a, b, c, d, e, f, g} {
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "n" {
			t.Fatalf("invalid n: %v", err)
		}
	}
}

func TestFactorBufferHasEmptyIdentityAndSortedFactors(t *testing.T) {
	if _, err := factors(0); err == nil {
		t.Fatal("accepted zero")
	}
	if f, err := factors(1); err != nil || f != (factorBuffer{}) {
		t.Fatalf("identity: %v %v", f, err)
	}
	f, err := factors(12)
	if err != nil || f[0] != (primePower{2, 2}) || f[1] != (primePower{3, 1}) || f[2] != (primePower{}) {
		t.Fatalf("sorted buffer: %v %v", f, err)
	}
}
