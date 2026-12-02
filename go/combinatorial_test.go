// Exact fixture replays and independent combinatorial identities.
package sequences

import (
	"errors"
	"math/big"
	"testing"
)

func combinatorialReplays[T Uint[T]](t *testing.T, small bool) {
	t.Helper()
	for _, c := range []struct {
		name                  string
		rows, errs, narrow, x int
		run                   func(replayCase) (T, error)
	}{
		{"binomial", 127, 2, 11, 125, func(c replayCase) (T, error) {
			return Binomial[T](replayArg[uint64](t, c, 0), replayArg[uint64](t, c, 1))
		}},
		{"catalan", 83, 13, 33, 70, func(c replayCase) (T, error) { return Catalan[T](replayArg[uint32](t, c, 0)) }},
		{"bell", 63, 20, 17, 43, func(c replayCase) (T, error) { return Bell[T](replayArg[uint32](t, c, 0)) }},
		{"stirling2", 128, 6, 5, 117, func(c replayCase) (T, error) {
			return Stirling2[T](replayArg[uint32](t, c, 0), replayArg[uint32](t, c, 1))
		}},
		{"stirling1", 128, 12, 4, 112, func(c replayCase) (T, error) {
			return Stirling1[T](replayArg[uint32](t, c, 0), replayArg[uint32](t, c, 1))
		}},
	} {
		t.Run(c.name, func(t *testing.T) {
			narrow := 0
			if small {
				narrow = c.narrow
			}
			checkReplay(t, replay(t, c.name, outputLimit[T](), c.run), replayReport{Rows: c.rows, ErrorRows: c.errs, TypeOverflowRows: narrow, XRows: c.x - narrow})
		})
	}
}

func TestBinomialCatalanBellStirling1Stirling2Replays(t *testing.T) {
	t.Run("U64", func(t *testing.T) { combinatorialReplays[U64](t, true) })
	t.Run("U128", func(t *testing.T) { combinatorialReplays[U128](t, false) })
}

func TestBinomialIdentities(t *testing.T) {
	for n := uint64(1); n < 60; n++ {
		for k := uint64(0); k <= n; k++ {
			a := value(Binomial[U128](n, k))
			require(t, a == value(Binomial[U128](n, n-k)), "symmetry %d,%d", n, k)
			if k > 0 && k < n {
				b, c := value(Binomial[U128](n-1, k-1)), value(Binomial[U128](n-1, k))
				require(t, toBig(a).Cmp(new(big.Int).Add(toBig(b), toBig(c))) == 0, "Pascal %d,%d", n, k)
			}
		}
	}
	for n := uint64(0); n < 120; n++ {
		sum := new(big.Int)
		for k := uint64(0); k <= n; k++ {
			sum.Add(sum, toBig(value(Binomial[U128](n, k))))
		}
		require(t, sum.Cmp(new(big.Int).Lsh(big.NewInt(1), uint(n))) == 0, "row sum %d", n)
	}
}

func TestBellAndStirlingSums(t *testing.T) {
	factorial := big.NewInt(1)
	for n := uint32(0); n < 40; n++ {
		sum2, sum1 := new(big.Int), new(big.Int)
		for k := uint32(0); k <= n; k++ {
			sum2.Add(sum2, toBig(value(Stirling2[U128](n, k))))
			if n < 30 {
				sum1.Add(sum1, toBig(value(Stirling1[U128](n, k))))
			}
		}
		require(t, toBig(value(Bell[U128](n))).Cmp(sum2) == 0, "Bell sum %d", n)
		if n > 0 {
			factorial.Mul(factorial, new(big.Int).SetUint64(uint64(n)))
		}
		if n < 30 {
			require(t, sum1.Cmp(factorial) == 0, "cycle sum %d", n)
		}
	}
}

func TestCatalanConvolution(t *testing.T) {
	for n := uint32(0); n < 30; n++ {
		sum := new(big.Int)
		for i := uint32(0); i <= n; i++ {
			a, b := value(Catalan[U128](i)), value(Catalan[U128](n-i))
			sum.Add(sum, new(big.Int).Mul(toBig(a), toBig(b)))
		}
		require(t, toBig(value(Catalan[U128](n+1))).Cmp(sum) == 0, "convolution %d", n)
	}
}

func sameCombinatorialTypes(t *testing.T, small U64, se error, large U128, le error) {
	t.Helper()
	if se == nil {
		require(t, le == nil && small.ToU128() == large, "type disagreement: %v %v", small, large)
	}
}

func TestBinomialCatalanBellStirling1Stirling2OutputTypesAgree(t *testing.T) {
	for n := uint32(0); n < 140; n++ {
		a, ae := Catalan[U64](n)
		b, be := Catalan[U128](n)
		sameCombinatorialTypes(t, a, ae, b, be)
		a, ae = Bell[U64](n)
		b, be = Bell[U128](n)
		sameCombinatorialTypes(t, a, ae, b, be)
		for k := uint32(0); k <= n+1; k++ {
			a, ae = Binomial[U64](uint64(n), uint64(k))
			b, be = Binomial[U128](uint64(n), uint64(k))
			sameCombinatorialTypes(t, a, ae, b, be)
			a, ae = Stirling1[U64](n, k)
			b, be = Stirling1[U128](n, k)
			sameCombinatorialTypes(t, a, ae, b, be)
			a, ae = Stirling2[U64](n, k)
			b, be = Stirling2[U128](n, k)
			sameCombinatorialTypes(t, a, ae, b, be)
		}
	}
}

func TestStirling1Stirling2BandChecksDomainBeforeSpecialCases(t *testing.T) {
	for _, f := range []func(uint32, uint32) (U128, error){Stirling1[U128], Stirling2[U128]} {
		for _, k := range []uint32{0, 1, 65536, 65537} {
			_, err := f(65536, k)
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == "n", "domain order: %v", err)
		}
	}
	require(t, value(Stirling1[U128](65535, 65535)) == (U128{Lo: 1}), "diagonal")
	require(t, value(Stirling2[U128](65535, 1)) == (U128{Lo: 1}), "single subset")
	for _, err := range []error{resultError(Stirling1[U128](37, 2)), resultError(Stirling2[U128](130, 2))} {
		require(t, errors.Is(err, ErrOverflow), "band overflow: %v", err)
	}
}
