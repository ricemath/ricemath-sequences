// Fibonacci and Lucas fixture replays, identities, and overflow boundaries.
package sequences

import (
	"errors"
	"math/big"
	"strconv"
	"strings"
	"testing"
)

func fibonacciReplays[T Uint[T]](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name string
		f    func(uint32) (T, error)
	}{{"fibonacci", Fibonacci[T]}, {"lucas", Lucas[T]}} {
		t.Logf("%s: %+v", c.name, replay(t, c.name, outputLimit[T](), func(r replayCase) (T, error) { return c.f(replayArg[uint32](t, r, 0)) }))
	}
	t.Logf("fibonacci_into: %+v", replay(t, "fibonacci_into", outputLimit[T](), func(c replayCase) ([]T, error) {
		out := make([]T, replayArg[uint32](t, c, 0))
		err := FibonacciInto(out)
		return out, err
	}))
}

func TestFibonacciLucasFibonacciIntoFibonacciIndexReplays(t *testing.T) {
	fibonacciReplays[U64](t)
	fibonacciReplays[U128](t)
	t.Logf("fibonacci_index: %+v", replay(t, "fibonacci_index", outputLimit[*uint32](), func(c replayCase) (*uint32, error) {
		n, ok := new(big.Int).SetString(c[1], 10)
		require(t, ok, "argument")
		return FibonacciIndex(fromBig(n)), nil
	}))
}

func TestFibonacciIdentities(t *testing.T) {
	f := func(n uint32) *big.Int { return toBig(value(Fibonacci[U128](n))) }
	for m := uint32(1); m < 60; m++ {
		for n := uint32(0); n < 60; n++ {
			a := new(big.Int).Mul(f(m), f(n+1))
			b := new(big.Int).Mul(f(m-1), f(n))
			require(t, f(m+n).Cmp(a.Add(a, b)) == 0, "addition %d,%d", m, n)
		}
	}
	for n := uint32(1); n < 90; n++ {
		a := new(big.Int).Mul(f(n-1), f(n+1))
		b := new(big.Int).Mul(f(n), f(n))
		want := int64(1)
		if n%2 != 0 {
			want = -1
		}
		require(t, a.Sub(a, b).Cmp(big.NewInt(want)) == 0, "Cassini")
		require(t, toBig(value(Lucas[U128](n))).Cmp(new(big.Int).Add(f(n-1), f(n+1))) == 0, "Lucas")
	}
	for m := uint32(1); m < 100; m++ {
		for n := uint32(1); n < 100; n++ {
			g := new(big.Int).GCD(nil, nil, new(big.Int).SetUint64(uint64(m)), new(big.Int).SetUint64(uint64(n)))
			require(t, new(big.Int).GCD(nil, nil, f(m), f(n)).Cmp(f(uint32(g.Uint64()))) == 0, "gcd")
		}
	}
}

func TestFibonacciTypesAndFormsAgree(t *testing.T) {
	out := make([]U128, 187)
	require(t, FibonacciInto(out) == nil, "prefix")
	for n, v := range out {
		require(t, value(Fibonacci[U128](uint32(n))) == v, "term")
		if small, err := Fibonacci[U64](uint32(n)); err == nil {
			require(t, small.ToU128() == v, "types")
		}
		want := uint32(n)
		if n == 2 {
			want = 1
		}
		index := FibonacciIndex(v)
		require(t, index != nil && *index == want, "index %d", n)
	}
	err := resultError(Fibonacci[U64](94))
	require(t, errors.Is(err, ErrOverflow) && strings.HasPrefix(err.Error(), "overflow"), "display")
	for _, n := range []uint32{187, ^uint32(0)} {
		require(t, errors.Is(resultError(Fibonacci[U128](n)), ErrOverflow), "stop %s", strconv.FormatUint(uint64(n), 10))
	}
	require(t, value(Lucas[U128](1)) == (U128{Lo: 1}), "Lucas start")
	require(t, FibonacciInto([]U128{}) == nil, "empty")
}
