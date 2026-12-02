// Fibonacci recurrence stops at the first unsigned overflow.
package sequences

import "testing"

func TestFibonacciStopsAtFirstOverflow(t *testing.T) {
	for _, n := range []uint32{187, ^uint32(0)} {
		_, ok := fibonacciTerm(U128{}, U128{Lo: 1}, n)
		require(t, !ok, "overflow at %d", n)
	}
	require(t, FibonacciInto(make([]U128, 187)) == nil, "last prefix fits")
}
