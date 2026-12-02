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

func TestInverseEulerTransformRecoversSignedSequences(t *testing.T) {
	for seed := int64(0); seed < 3; seed++ {
		a, b, recovered, work := make([]big.Int, 25), make([]big.Int, 25), make([]big.Int, 25), make([]big.Int, 25)
		for n := range a {
			k := int64(n)
			a[n].SetInt64((k*k+seed*k+seed)%7 - 3)
		}
		require(t, EulerTransform(a, b, work) == nil, "forward")
		require(t, InverseEulerTransform(b, recovered, work) == nil, "inverse")
		require(t, output(signedOutput(a)) == output(signedOutput(recovered)), "roundtrip")
	}
}

func TestEulerTransformMatchesPartitionProducts(t *testing.T) {
	for _, step := range []int{1, 2} {
		a, out, work := make([]big.Int, 50), make([]big.Int, 50), make([]big.Int, 50)
		p := make([]big.Int, 51)
		p[0].SetInt64(1)
		for k := 1; k <= 50; k++ {
			if k%step == 0 {
				a[k-1].SetInt64(1)
			}
		}
		for part := step; part <= 50; part += step {
			for n := part; n <= 50; n++ {
				p[n].Add(&p[n], &p[n-part])
			}
		}
		require(t, EulerTransform(a, out, work) == nil, "product")
		require(t, output(signedOutput(out)) == output(signedOutput(p[1:])), "partitions")
	}
	a, out, work := make([]big.Int, 50), make([]big.Int, 50), make([]big.Int, 50)
	a[0].SetInt64(1)
	require(t, EulerTransform(a, out, work) == nil, "one part")
	for i := range out {
		require(t, out[i].Cmp(big.NewInt(1)) == 0, "constant")
	}
}

func TestEulerTransformMoebiusAndChecks(t *testing.T) {
	for _, c := range []struct{ n, sign int }{{1, 1}, {2, -1}, {4, 0}, {6, 1}, {30, -1}, {49, 0}, {101, -1}} {
		require(t, eulerMu(c.n) == c.sign, "mu %d", c.n)
	}
	for _, f := range []func([]big.Int, []big.Int, []big.Int) error{EulerTransform, InverseEulerTransform} {
		for _, c := range []struct {
			out, work int
			name      string
		}{{0, 0, "out"}, {1, 0, "work"}} {
			var invalid *InvalidInputError
			err := f(signedList("[1]"), make([]big.Int, c.out), make([]big.Int, c.work))
			require(t, errors.As(err, &invalid) && invalid.Name == c.name, "check order")
		}
		out, work := signedList("[0,99]"), signedList("[0,88]")
		require(t, f(signedList("[1]"), out, work) == nil && out[1].Int64() == 99 && work[1].Int64() == 88, "tails")
		require(t, f(nil, nil, nil) == nil, "empty")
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
	// c1 is minimum; c2 is zero, so the inverse must reject negating c1 before adding.
	b := make([]big.Int, 2)
	b[0].Set(minimum)
	require(t, errors.Is(InverseEulerTransform(b, make([]big.Int, 2), make([]big.Int, 2)), ErrOverflow), "inverse product before cancellation")
}
