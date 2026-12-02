// Integer recurrence guessing: fixtures, known orders, CRT, and validation boundaries.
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
	t.Logf("guess_linear_recurrence: %+v", r)
	checkReplay(t, r, replayReport{Rows: 17, ErrorRows: 3, XRows: 12})
}

func guessSolve(t *testing.T, seq []big.Int) []big.Int {
	t.Helper()
	out := make([]big.Int, len(seq))
	length, err := GuessLinearRecurrence(seq, out, make([]uint64, 5*len(seq)+2))
	require(t, err == nil, "guess: %v", err)
	if length == nil {
		return nil
	}
	guessReproduces(t, seq, out[:*length])
	return out[:*length]
}

func TestGuessLinearRecurrenceKnownOrdersScalingAndShortPrefixes(t *testing.T) {
	for _, text := range []string{"[-2]", "[1,1]", "[2,-1,1]", "[1,0,-1,1]"} {
		coeffs := signedList(text)
		order := len(coeffs)
		seq := make([]big.Int, order)
		seq[order-1].SetInt64(1)
		for n := order; n < 20; n++ {
			sum := new(big.Int)
			for j := range coeffs {
				sum.Add(sum, new(big.Int).Mul(&coeffs[j], &seq[n-j-1]))
			}
			seq = append(seq, *sum)
		}
		for _, scale := range []int64{1, 3} {
			scaled := make([]big.Int, len(seq))
			for i := range seq {
				scaled[i].Mul(&seq[i], big.NewInt(scale))
			}
			got := guessSolve(t, scaled)
			require(t, len(got) == order, "order %s", text)
			for j := range coeffs {
				require(t, got[j].Cmp(&coeffs[j]) == 0, "coeff %s", text)
			}
		}
		for length := 0; length < 2*order; length++ {
			found := guessSolve(t, seq[:length])
			require(t, found == nil || len(found) < order, "short prefix")
		}
	}
}

func TestGuessLinearRecurrenceCRTAndModularDegeneracies(t *testing.T) {
	coefficient := new(big.Int).Add(new(big.Int).Lsh(big.NewInt(1), 31), big.NewInt(1))
	for _, sign := range []int64{1, -1} {
		c := new(big.Int).Mul(coefficient, big.NewInt(sign))
		seq := make([]big.Int, 4)
		seq[0].SetInt64(1)
		for i := 1; i < 4; i++ {
			seq[i].Mul(&seq[i-1], c)
		}
		got := guessSolve(t, seq)
		require(t, len(got) == 1 && got[0].Cmp(c) == 0, "large CRT coefficient")
	}
	p1, p2 := new(big.Int).SetUint64(guessP1), new(big.Int).SetUint64(guessP2)
	for _, v := range []*big.Int{p1, p2, new(big.Int).Mul(p1, p2)} {
		seq := make([]big.Int, 4)
		for i := range seq {
			seq[i].Set(v)
		}
		require(t, guessSolve(t, seq) == nil, "modular degeneration")
	}
	seq := make([]big.Int, 4)
	for i := range seq {
		seq[i].Neg(new(big.Int).Lsh(big.NewInt(1), 127))
	}
	got := guessSolve(t, seq)
	require(t, len(got) == 1 && got[0].Int64() == 1, "negative endpoint")
	require(t, guessSolve(t, nil) != nil && len(guessSolve(t, make([]big.Int, 4))) == 0, "empty/zero recurrence")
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
