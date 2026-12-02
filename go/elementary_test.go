// Exact elementary fixture replays and independent recurrence properties.
package sequences

import (
	"errors"
	"math/big"
	"testing"
)

func elementaryReplays[T Uint[T]](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name                  string
		rows, errs, narrow, x int
		run                   func(replayCase) (T, error)
	}{
		{"factorial", 43, 8, 14, 35, func(c replayCase) (T, error) { return Factorial[T](replayArg[uint32](t, c, 0)) }},
		{"double_factorial", 73, 16, 23, 57, func(c replayCase) (T, error) { return DoubleFactorial[T](replayArg[uint32](t, c, 0)) }},
		{"subfactorial", 43, 8, 14, 35, func(c replayCase) (T, error) { return Subfactorial[T](replayArg[uint32](t, c, 0)) }},
		{"polygonal", 110, 38, 29, 0, func(c replayCase) (T, error) {
			return Polygonal[T](replayArg[uint32](t, c, 0), replayArg[uint64](t, c, 1))
		}},
		{"pyramidal", 110, 41, 29, 0, func(c replayCase) (T, error) {
			return Pyramidal[T](replayArg[uint32](t, c, 0), replayArg[uint64](t, c, 1))
		}},
	} {
		report := replay(t, c.name, outputLimit[T](), c.run)
		narrow := 0
		if outputLimit[T]().Hi == 0 {
			narrow = c.narrow
		}
		x := c.x
		if x != 0 {
			x -= narrow
		}
		checkReplay(t, report, replayReport{Rows: c.rows, ErrorRows: c.errs, TypeOverflowRows: narrow, XRows: x})
	}
}

func TestFactorialDoubleFactorialSubfactorialPolygonalPyramidalReplays(t *testing.T) {
	elementaryReplays[U64](t)
	elementaryReplays[U128](t)
	checkReplay(t, replay(t, "polygonal_index", outputLimit[*uint64](), func(c replayCase) (*uint64, error) {
		return PolygonalIndex(replayArg[uint32](t, c, 0), replayArg[uint64](t, c, 1))
	}), replayReport{Rows: 141, ErrorRows: 12})
}

func TestFactorialIdentities(t *testing.T) {
	for n := uint32(1); n < 34; n++ {
		a, b := value(Factorial[U128](n)), value(Factorial[U128](n-1))
		require(t, toBig(a).Cmp(new(big.Int).Mul(new(big.Int).SetUint64(uint64(n)), toBig(b))) == 0, "factorial %d", n)
		if n < 16 {
			a, b = value(DoubleFactorial[U128](2*n)), value(DoubleFactorial[U128](2*n-1))
			require(t, new(big.Int).Mul(toBig(a), toBig(b)).Cmp(toBig(value(Factorial[U128](2*n)))) == 0, "double %d", n)
		}
		if n >= 2 {
			a, b = value(Subfactorial[U128](n-1)), value(Subfactorial[U128](n-2))
			want := new(big.Int).Mul(new(big.Int).SetUint64(uint64(n-1)), new(big.Int).Add(toBig(a), toBig(b)))
			require(t, want.Cmp(toBig(value(Subfactorial[U128](n)))) == 0, "derangement %d", n)
		}
	}
}

func TestPolygonalDifferencesAndMembership(t *testing.T) {
	for _, s := range []uint32{3, 4, 5, 7, 100} {
		for n := uint64(1); n < 200; n++ {
			p := value(Polygonal[U64](s, n))
			require(t, p-value(Polygonal[U64](s, n-1)) == U64(1+uint64(s-2)*(n-1)), "difference")
			a, b := value(Pyramidal[U128](s, n)), value(Pyramidal[U128](s, n-1))
			require(t, new(big.Int).Sub(toBig(a), toBig(b)).Cmp(toBig(p.ToU128())) == 0, "layers")
			if n >= 2 {
				index, err := PolygonalIndex(s, uint64(p))
				require(t, err == nil && index != nil && *index == n, "membership")
				index, err = PolygonalIndex(s, uint64(p)+1)
				require(t, err == nil && index == nil, "nonmember")
			}
		}
	}
}

func TestPolygonalInputChecksPrecedeArithmetic(t *testing.T) {
	for s := uint32(0); s < 3; s++ {
		for _, err := range []error{resultError(Polygonal[U128](s, ^uint64(0))), resultError(Pyramidal[U128](s, ^uint64(0))), resultError(PolygonalIndex(s, 0))} {
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == "s", "checks: %v", err)
		}
	}
	for _, s := range []uint32{3, 4, ^uint32(0)} {
		for x := uint64(0); x < 2; x++ {
			index, err := PolygonalIndex(s, x)
			require(t, err == nil && index != nil && *index == x, "special member")
		}
	}
}

func TestFactorialReducedProducts(t *testing.T) {
	for _, n := range []U128{{}, {Lo: 1}, {Lo: 1 << 33}, {Hi: ^uint64(0), Lo: ^uint64(0)}} {
		got, ok := elementaryTriples(n)
		b := toBig(n)
		want := new(big.Int).Mul(new(big.Int).Add(b, big.NewInt(1)), b)
		want.Mul(want, new(big.Int).Sub(b, big.NewInt(1))).Quo(want, big.NewInt(6))
		require(t, ok == (want.BitLen() <= 128), "triple fit")
		if ok {
			require(t, toBig(got).Cmp(want) == 0, "triple value")
		}
	}
	got, ok := elementaryPairs(U128{})
	require(t, ok && got == (U128{}), "zero pairs")
}

func TestFactorialPolygonalOutputTypesAgree(t *testing.T) {
	for n := uint32(0); n < 80; n++ {
		for _, f := range []struct {
			small func(uint32) (U64, error)
			wide  func(uint32) (U128, error)
		}{{Factorial[U64], Factorial[U128]}, {DoubleFactorial[U64], DoubleFactorial[U128]}, {Subfactorial[U64], Subfactorial[U128]}} {
			if small, err := f.small(n); err == nil {
				require(t, small.ToU128() == value(f.wide(n)), "factorial types")
			}
		}
	}
	indices := make([]uint64, 200, 203)
	for n := range indices {
		indices[n] = uint64(n)
	}
	indices = append(indices, 1<<32, 1<<33, ^uint64(0))
	for _, s := range []uint32{3, 4, 5, 7, 100, ^uint32(0)} {
		for _, f := range []struct {
			small func(uint32, uint64) (U64, error)
			wide  func(uint32, uint64) (U128, error)
		}{{Polygonal[U64], Polygonal[U128]}, {Pyramidal[U64], Pyramidal[U128]}} {
			for _, index := range indices {
				if small, err := f.small(s, index); err == nil {
					require(t, small.ToU128() == value(f.wide(s, index)), "figurate types")
				}
			}
		}
	}
}

func TestFactorialOverflowErrorType(t *testing.T) {
	for _, err := range []error{resultError(Factorial[U64](21)), resultError(Factorial[U128](35)), resultError(Factorial[U128](^uint32(0)))} {
		var overflow *OverflowError
		require(t, errors.As(err, &overflow) && overflow.Reason == elementaryReason, "typed overflow: %v", err)
	}
}
