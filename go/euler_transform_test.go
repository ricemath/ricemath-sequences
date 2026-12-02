// Euler transform fixture replays and independent product identities.
package sequences

import (
	"errors"
	"math/big"
	"strings"
	"testing"
)

func signedList(text string) []big.Int {
	text = strings.Trim(text, "[]")
	if text == "" {
		return nil
	}
	parts := strings.Split(text, ",")
	out := make([]big.Int, len(parts))
	for i, p := range parts {
		out[i].SetString(p, 10)
	}
	return out
}

func signedOutput(a []big.Int) []string {
	out := make([]string, len(a))
	for i := range a {
		out[i] = a[i].String()
	}
	return out
}

func TestEulerTransformInverseEulerTransformReplays(t *testing.T) {
	for _, c := range []struct {
		name       string
		rows, errs int
		f          func([]big.Int, []big.Int, []big.Int) error
	}{{"euler_transform", 11, 2, EulerTransform}, {"inverse_euler_transform", 10, 4, InverseEulerTransform}} {
		checkReplay(t, replay(t, c.name, outputLimit[U128](), func(r replayCase) ([]string, error) {
			a := signedList(strings.Split(r[1], ";")[0])
			out, work := make([]big.Int, replayArg[uint64](t, r, 1)), make([]big.Int, replayArg[uint64](t, r, 2))
			err := c.f(a, out, work)
			if err != nil {
				return nil, err
			}
			return signedOutput(out[:len(a)]), nil
		}), replayReport{Rows: c.rows, ErrorRows: c.errs})
	}
}

func TestEulerTransformCheckedSignedBoundaries(t *testing.T) {
	minimum := new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))
	maximum := new(big.Int).Sub(new(big.Int).Neg(minimum), big.NewInt(1))
	for _, c := range []struct {
		n     *big.Int
		valid bool
	}{{minimum, true}, {maximum, true}, {new(big.Int).Sub(minimum, big.NewInt(1)), false}, {new(big.Int).Add(maximum, big.NewInt(1)), false}} {
		require(t, (eulerCheck(c.n) == nil) == c.valid, "signed boundary %s", c.n)
	}
	for _, f := range []func([]big.Int, []big.Int, []big.Int) error{EulerTransform, InverseEulerTransform} {
		a, out, work := signedList("[0,0]"), make([]big.Int, 2), make([]big.Int, 2)
		a[1].Set(maximum)
		require(t, errors.Is(f(a, out, work), ErrOverflow), "checked multiplication")
		a = signedList("[0]")
		a[0].Set(minimum)
		require(t, f(a, out, work) == nil && out[0].Cmp(minimum) == 0, "negative endpoint")
	}
	// The inverse must reject the overflowing c1*b1 product before subtracting it.
	b := make([]big.Int, 2)
	b[0].Set(minimum)
	require(t, errors.Is(InverseEulerTransform(b, make([]big.Int, 2), make([]big.Int, 2)), ErrOverflow), "inverse product before cancellation")
}
