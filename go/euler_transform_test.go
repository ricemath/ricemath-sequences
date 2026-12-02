// Euler transform fixture replays and checked signed arithmetic boundaries.
package sequences

import (
	"math/big"
	"strings"
	"testing"
)

func signedList(text string) []big.Int {
	parts := strings.FieldsFunc(text, func(r rune) bool { return strings.ContainsRune("[],", r) })
	out := make([]big.Int, len(parts))
	for i, p := range parts {
		out[i].SetString(p, 10)
	}
	return out
}

func TestEulerTransformInverseEulerTransformReplays(t *testing.T) {
	for _, c := range []struct {
		name       string
		rows, errs int
		f          func([]big.Int, []big.Int, []big.Int) error
	}{{"euler_transform", 11, 2, EulerTransform}, {"inverse_euler_transform", 10, 4, InverseEulerTransform}} {
		checkReplay(t, replay(t, c.name, outputLimit[U128](), func(r replayCase) (string, error) {
			a := signedList(strings.Split(r[1], ";")[0])
			out, work := make([]big.Int, replayArg[uint64](t, r, 1)), make([]big.Int, replayArg[uint64](t, r, 2))
			err := c.f(a, out, work)
			if err != nil {
				return "", err
			}
			text := make([]string, len(a))
			for i := range text {
				text[i] = out[i].String()
			}
			return "[" + strings.Join(text, ",") + "]", nil
		}), replayReport{Rows: c.rows, ErrorRows: c.errs})
	}
}

func TestEulerTransformCheckedSignedBoundaries(t *testing.T) {
	minimum := new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))
	for _, f := range []func([]big.Int, []big.Int, []big.Int) error{EulerTransform, InverseEulerTransform} {
		a, out := make([]big.Int, 1), make([]big.Int, 1)
		a[0].Set(minimum)
		require(t, f(a, out, make([]big.Int, 1)) == nil && out[0].Cmp(minimum) == 0, "negative endpoint")
	}
}
