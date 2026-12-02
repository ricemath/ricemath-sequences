// Fixture replays and independent recurrence checks over prime fields.
package sequences

import (
	"encoding/json"
	"errors"
	"math/big"
	"reflect"
	"strings"
	"testing"
)

func bmReproduces(t *testing.T, seq []uint64, p uint64, coefficients []uint64) {
	t.Helper()
	for n := len(coefficients); n < len(seq); n++ {
		sum := new(big.Int)
		for j, c := range coefficients {
			sum.Add(sum, new(big.Int).Mul(new(big.Int).SetUint64(c), new(big.Int).SetUint64(seq[n-j-1])))
		}
		sum.Mod(sum, new(big.Int).SetUint64(p))
		require(t, sum.Uint64() == seq[n], "recurrence at %d: %v", n, coefficients)
	}
}

func TestBerlekampMasseyReplayAndFixtureReproduction(t *testing.T) {
	type recurrence struct {
		Length       int
		Coefficients []uint64
	}
	report := replay(t, "berlekamp_massey", outputLimit[[]uint64](), func(c replayCase) (recurrence, error) {
		field := strings.Split(c[1], ";")[0]
		var seq []uint64
		err := json.Unmarshal([]byte(field), &seq)
		require(t, err == nil, "sequence: %v", err)
		p := replayArg[uint64](t, c, 1)
		out := make([]uint64, replayArg[uint64](t, c, 2))
		work := make([]uint64, replayArg[uint64](t, c, 3))
		length, err := BerlekampMassey(seq, p, out, work)
		if err == nil {
			bmReproduces(t, seq, p, out[:length])
		}
		return recurrence{length, out[:length]}, err
	})
	checkReplay(t, report, replayReport{Rows: 13, ErrorRows: 4})
}

func bmSolve(t *testing.T, seq []uint64, p uint64) []uint64 {
	t.Helper()
	out, work := make([]uint64, len(seq)+2), make([]uint64, 2*len(seq)+5)
	length, err := BerlekampMassey(seq, p, out, work)
	require(t, err == nil, "solve: %v", err)
	bmReproduces(t, seq, p, out[:length])
	return out[:length]
}

func TestBerlekampMasseyKnownRecurrencesAndLCG(t *testing.T) {
	fib := []uint64{0, 1}
	for n := 2; n < 30; n++ {
		fib = append(fib, (fib[n-1]+fib[n-2])%1000000007)
	}
	powers, random := make([]uint64, 20), make([]uint64, 20)
	x, y := uint64(1), uint64(7)
	for n := range powers {
		powers[n], x = x, x*2%101
		y = (uint64(y*17) + 13) % 97
		random[n] = y
	}
	p := uint64(18446744073709551557)
	for _, seq := range [][]uint64{nil, make([]uint64, 20)} {
		require(t, len(bmSolve(t, seq, 2)) == 0, "zero recurrence")
	}
	require(t, reflect.DeepEqual(bmSolve(t, fib, 1000000007), []uint64{1, 1}), "Fibonacci recurrence")
	require(t, reflect.DeepEqual(bmSolve(t, powers, 101), []uint64{2}), "powers recurrence")
	require(t, reflect.DeepEqual(bmSolve(t, []uint64{p - 1, 1, p - 1, 1}, p), []uint64{p - 1}), "boundary recurrence")
	require(t, reflect.DeepEqual(bmSolve(t, []uint64{0, 0, 1}, 2), []uint64{0, 0, 1}), "delayed recurrence")
	require(t, len(bmSolve(t, random, 97)) <= 10, "LCG length")
}

func TestBerlekampMasseyInputCheckOrderAndBuffers(t *testing.T) {
	for _, c := range []struct {
		seq       []uint64
		p         uint64
		out, work int
		name      string
	}{
		{[]uint64{2, 0}, 4, 0, 0, "p"},
		{[]uint64{2, 0}, 2, 0, 0, "seq"},
		{[]uint64{1, 0}, 2, 1, 0, "out"},
		{[]uint64{1, 0}, 2, 2, 5, "work"},
		{nil, 2, 0, 1, "work"},
	} {
		_, err := BerlekampMassey(c.seq, c.p, make([]uint64, c.out), make([]uint64, c.work))
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == c.name, "validation: %v", err)
	}
}

func TestBerlekampMasseySubtractionAtBoundaries(t *testing.T) {
	m := ^uint64(0)
	for _, c := range [][4]uint64{{0, 0, 2, 0}, {0, 1, 2, 1}, {m - 2, m - 3, m, 1}, {1, m - 1, m, 2}} {
		require(t, subMod(c[0], c[1], c[2]) == c[3], "subtraction: %v", c)
	}
}
