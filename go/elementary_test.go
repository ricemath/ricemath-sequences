// Exact elementary fixture replays and independent recurrence properties.
package sequences

import (
	"errors"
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

func TestFactorialOverflowErrorType(t *testing.T) {
	for _, err := range []error{resultError(Factorial[U64](21)), resultError(Factorial[U128](35)), resultError(Factorial[U128](^uint32(0)))} {
		var overflow *OverflowError
		require(t, errors.As(err, &overflow) && overflow.Reason == elementaryReason, "typed overflow: %v", err)
	}
}
