// Integer recurrence guessing: fixtures, CRT, and validation boundaries.
package sequences

import (
	"errors"
	"math/big"
	"strings"
	"testing"
)

func guessReproduces(t *testing.T, seq, coeffs []big.Int) {
	t.Helper()
	for n := len(coeffs); n < len(seq); n++ {
		sum := new(big.Int)
		for j := range coeffs {
			sum.Add(sum, new(big.Int).Mul(&coeffs[j], &seq[n-j-1]))
		}
		require(t, sum.Cmp(&seq[n]) == 0, "recurrence mismatch n=%d", n)
	}
}

func TestGuessLinearRecurrenceReplayAndFixtureReproduction(t *testing.T) {
	r := replay(t, "guess_linear_recurrence", outputLimit[U128](), func(c replayCase) (string, error) {
		seq := signedList(strings.Split(c[1], ";")[0])
		out := make([]big.Int, replayArg[uint64](t, c, 1))
		length, err := GuessLinearRecurrence(seq, out, make([]uint64, replayArg[uint64](t, c, 2)))
		if err != nil {
			return "", err
		}
		if length == nil {
			return "none", nil
		}
		guessReproduces(t, seq, out[:*length])
		text := make([]string, *length)
		for i := range text {
			text[i] = out[i].String()
		}
		return output(*length) + ";[" + strings.Join(text, ",") + "]", nil
	})
	checkReplay(t, r, replayReport{Rows: 17, ErrorRows: 3, XRows: 12})
}

func TestGuessLinearRecurrenceInputOrderAndBufferBoundaries(t *testing.T) {
	seq := signedList("[1,1,1,1]")
	out := make([]big.Int, 5)
	work := make([]uint64, 23)
	for _, c := range []struct {
		out, work int
		name      string
	}{{3, 0, "out"}, {4, 21, "work"}} {
		_, err := GuessLinearRecurrence(seq, out[:c.out], work[:c.work])
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == c.name, "validation order: %v", err)
	}
	length, err := GuessLinearRecurrence(seq, out, work)
	require(t, err == nil && length != nil && *length == 1 && out[0].Int64() == 1, "buffer boundary: %v", err)
	_, err = GuessLinearRecurrence(nil, nil, make([]uint64, 1))
	var invalid *InvalidInputError
	require(t, errors.As(err, &invalid) && invalid.Name == "work", "empty work: %v", err)
}

func TestGuessLinearRecurrenceCRTSymmetricBoundaries(t *testing.T) {
	half := new(big.Int).Mul(new(big.Int).SetUint64(guessP1), new(big.Int).SetUint64(guessP2))
	half.Quo(half, big.NewInt(2))
	inverse := powMod(guessP1%guessP2, guessP2-2, guessP2)
	for _, v := range []*big.Int{big.NewInt(0), big.NewInt(1), big.NewInt(-1), half, new(big.Int).Neg(half)} {
		r1 := new(big.Int).Mod(v, new(big.Int).SetUint64(guessP1)).Uint64()
		r2 := new(big.Int).Mod(v, new(big.Int).SetUint64(guessP2)).Uint64()
		require(t, guessLift(r1, r2, inverse).Cmp(v) == 0, "CRT boundary %s", v)
	}
}

func TestGuessLinearRecurrenceExactCheckOverflowAndEarlyMismatch(t *testing.T) {
	maximum := new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 127), big.NewInt(1))
	for _, c := range []struct {
		seq, coeffs     []big.Int
		overflow, match bool
	}{
		{[]big.Int{*maximum, {}}, signedList("[2]"), true, false},
		{[]big.Int{*maximum, *big.NewInt(1), *maximum, {}}, signedList("[1,1,-1]"), true, false},
		{[]big.Int{*big.NewInt(1), {}, *maximum}, signedList("[2]"), false, false},
		{nil, nil, false, true},
	} {
		got, err := guessVerify(c.seq, c.coeffs)
		require(t, errors.Is(err, ErrOverflow) == c.overflow && got == c.match, "exact check: %v %v", got, err)
	}
}
