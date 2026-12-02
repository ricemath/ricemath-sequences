// Recurrence fixture replays and exact, modular, and checked-step properties.
package sequences

import (
	"errors"
	"math/big"
	"strings"
	"testing"
)

func TestLinearRecurrenceNthReplays(t *testing.T) {
	r := replay(t, "linear_recurrence_nth", outputLimit[U128](), func(c replayCase) (string, error) {
		a := strings.Split(c[1], ";")
		got, err := LinearRecurrenceNth(signedList(a[0]), signedList(a[1]), replayArg[uint64](t, c, 2), make([]big.Int, replayArg[uint64](t, c, 3)))
		if err != nil {
			return "", err
		}
		return got.String(), nil
	})
	checkReplay(t, r, replayReport{Rows: 19, ErrorRows: 5, XRows: 12})
}

func recurrenceResidues(text string) []uint64 {
	a := signedList(text)
	out := make([]uint64, len(a))
	for i := range a {
		out[i] = a[i].Uint64()
	}
	return out
}

func TestLinearRecurrenceNthModReplays(t *testing.T) {
	r := replay(t, "linear_recurrence_nth_mod", outputLimit[uint64](), func(c replayCase) (uint64, error) {
		a := strings.Split(c[1], ";")
		return LinearRecurrenceNthMod(recurrenceResidues(a[0]), recurrenceResidues(a[1]), replayArg[uint64](t, c, 2), replayArg[uint64](t, c, 3), make([]uint64, replayArg[uint64](t, c, 4)))
	})
	checkReplay(t, r, replayReport{Rows: 13, ErrorRows: 4})
}

func TestLinearRecurrenceNthExactFibonacciRecurrenceMatchesFibonacci(t *testing.T) {
	for n := uint32(0); n <= 184; n++ {
		got := value(LinearRecurrenceNth(signedList("[1,1]"), signedList("[0,1]"), uint64(n), make([]big.Int, 2)))
		require(t, got.Cmp(toBig(value(Fibonacci[U128](n)))) == 0, "Fibonacci n=%d", n)
	}
}

func TestLinearRecurrenceNthModFibonacciMod2HasPeriod3(t *testing.T) {
	for n := uint64(0); n < 24; n++ {
		want := uint64(1)
		if n%3 == 0 {
			want = 0
		}
		require(t, value(LinearRecurrenceNthMod([]uint64{1, 1}, []uint64{0, 1}, n, 2, make([]uint64, 8))) == want, "period n=%d", n)
	}
}

func TestLinearRecurrenceNthCheckedStepSumsInAscendingJAndStops(t *testing.T) {
	maximum := new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 127), big.NewInt(1))
	large := new(big.Int).Lsh(big.NewInt(1), 126)
	newest := new(big.Int).Add(large, big.NewInt(1))
	for _, c := range []struct {
		coeffs, window []big.Int
		start          int
		want           int64
		overflow       bool
	}{
		{signedList("[1,1]"), signedList("[0,1]"), 0, 1, false},
		{signedList("[1,1]"), signedList("[3,5]"), 1, 8, false},
		{[]big.Int{*maximum, *big.NewInt(1), *big.NewInt(-1)}, signedList("[1,1,1]"), 0, 0, true},
		{signedList("[2,-1]"), []big.Int{*large, *newest}, 0, 0, true},
	} {
		got, err := recurrenceStep(c.coeffs, c.window, c.start)
		require(t, errors.Is(err, ErrOverflow) == c.overflow && (c.overflow || err == nil && got.Int64() == c.want), "step: %v", err)
	}
}

func TestLinearRecurrenceNthModAddModReducesASumPastTheModulus(t *testing.T) {
	p := ^uint64(0)
	for _, c := range [][4]uint64{{5, 6, 7, 4}, {p - 1, p - 1, p, p - 2}, {p - 1, 1, p, 0}} {
		require(t, recurrenceAddMod(c[0], c[1], c[2]) == c[3], "add %v", c)
	}
}

func TestLinearRecurrenceNthModMulReduceReducesFromTheHighDegree(t *testing.T) {
	work := make([]uint64, 8)
	work[3] = 1
	for _, c := range [][3]uint64{{1000, 1, 1}, {1000, 2, 3}, {2, 1, 1}} {
		recurrenceMulReduce(work, []uint64{1, 1}, c[0], 2, 2, 2)
		require(t, work[2] == c[1] && work[3] == c[2], "reduction %v: %v", c, work)
	}
	one := []uint64{0, 5, 0, 0}
	recurrenceMulReduce(one, []uint64{5}, 7, 1, 1, 1)
	require(t, one[1] == 4, "order one reduction")
}
