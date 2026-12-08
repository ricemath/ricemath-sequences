// Exact replays of all scalar and prefix APIs, including typed refusals.
package sequences

import (
	"errors"
	"math/big"
	"testing"
)

func elementaryReplays[T Uint[T]](t *testing.T) {
	t.Helper()
	arg := func(c replayCase) uint32 { return replayArg[uint32](t, c, 0) }
	for _, c := range []struct {
		name string
		rows int
		run  func(replayCase) (any, error)
	}{
		{"factorial", 43, func(c replayCase) (any, error) { return Factorial[T](arg(c)) }},
		{"double_factorial", 73, func(c replayCase) (any, error) { return DoubleFactorial[T](arg(c)) }},
		{"subfactorial", 43, func(c replayCase) (any, error) { return Subfactorial[T](arg(c)) }},
		{"polygonal", 110, func(c replayCase) (any, error) { return Polygonal[T](arg(c), replayArg[uint64](t, c, 1)) }},
		{"pyramidal", 110, func(c replayCase) (any, error) { return Pyramidal[T](arg(c), replayArg[uint64](t, c, 1)) }},
		{"fibonacci", 203, func(c replayCase) (any, error) { return Fibonacci[T](arg(c)) }},
		{"lucas", 203, func(c replayCase) (any, error) { return Lucas[T](arg(c)) }},
		{"fibonacci_into", 10, func(c replayCase) (any, error) {
			out := make([]T, arg(c))
			err := FibonacciInto(out)
			return out, err
		}},
	} {
		r := replay(t, c.name, outputLimit[T](), c.run)
		t.Logf("%s %T: %+v", c.name, *new(T), r)
		require(t, !replayCounts || r.Rows == c.rows, "row count for %s", c.name)
	}
}

func TestFactorialDoubleFactorialFibonacciLucasReplays(t *testing.T) {
	elementaryReplays[U64](t)
	elementaryReplays[U128](t)
	checkReplay(t, replay(t, "polygonal_index", outputLimit[*uint64](), func(c replayCase) (*uint64, error) {
		return PolygonalIndex(replayArg[uint32](t, c, 0), replayArg[uint64](t, c, 1))
	}), replayReport{Rows: 141, ErrorRows: 12})
	checkReplay(t, replay(t, "fibonacci_index", outputLimit[*uint32](), func(c replayCase) (*uint32, error) {
		n, ok := new(big.Int).SetString(c[1], 10)
		require(t, ok, "argument")
		return FibonacciIndex(fromBig(n)), nil
	}), replayReport{Rows: 43})
}

func TestFactorialOverflowErrorType(t *testing.T) {
	for _, err := range []error{resultError(Factorial[U64](21)), resultError(Factorial[U128](35)), resultError(Factorial[U128](^uint32(0)))} {
		var overflow *OverflowError
		require(t, errors.As(err, &overflow) && overflow.Reason == elementaryReason, "typed overflow: %v", err)
	}
}
