// Fibonacci and Lucas fixture replays, identities, and overflow boundaries.
package sequences

import (
	"math/big"
	"testing"
)

func fibonacciReplays[T Uint[T]](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name            string
		errs, narrow, x int
		f               func(uint32) (T, error)
	}{{"fibonacci", 16, 93, 187, Fibonacci[T]}, {"lucas", 18, 92, 185, Lucas[T]}} {
		narrow := 0
		if outputLimit[T]().Hi == 0 {
			narrow = c.narrow
		}
		checkReplay(t, replay(t, c.name, outputLimit[T](), func(r replayCase) (T, error) { return c.f(replayArg[uint32](t, r, 0)) }), replayReport{Rows: 203, ErrorRows: c.errs, TypeOverflowRows: narrow, XRows: c.x - narrow})
	}
	narrow := 0
	if outputLimit[T]().Hi == 0 {
		narrow = 3
	}
	checkReplay(t, replay(t, "fibonacci_into", outputLimit[T](), func(c replayCase) ([]T, error) {
		out := make([]T, replayArg[uint32](t, c, 0))
		err := FibonacciInto(out)
		return out, err
	}), replayReport{Rows: 10, ErrorRows: 1, TypeOverflowRows: narrow, XRows: 9 - narrow})
}

func TestFibonacciLucasFibonacciIntoFibonacciIndexReplays(t *testing.T) {
	fibonacciReplays[U64](t)
	fibonacciReplays[U128](t)
	checkReplay(t, replay(t, "fibonacci_index", outputLimit[*uint32](), func(c replayCase) (*uint32, error) {
		n, ok := new(big.Int).SetString(c[1], 10)
		require(t, ok, "argument")
		return FibonacciIndex(fromBig(n)), nil
	}), replayReport{Rows: 43})
}
