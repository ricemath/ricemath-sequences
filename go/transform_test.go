// Transform fixture replays, inverse identities, checked steps, and API coverage.
package sequences

import (
	"errors"
	"math/big"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
)

type transformFunc func([]big.Int, []big.Int) error

func transformCases() []struct {
	name string
	errs int
	f    transformFunc
} {
	return []struct {
		name string
		errs int
		f    transformFunc
	}{
		{"binomial_transform", 5, BinomialTransform},
		{"inverse_binomial_transform", 3, InverseBinomialTransform},
		{"mobius_transform", 1, MobiusTransform},
		{"inverse_mobius_transform", 2, InverseMobiusTransform},
	}
}

func transformText(a []big.Int) string {
	parts := make([]string, len(a))
	for i := range a {
		parts[i] = a[i].String()
	}
	return "[" + strings.Join(parts, ",") + "]"
}

func TestBinomialTransformInverseBinomialTransformMobiusTransformInverseMobiusTransformReplays(t *testing.T) {
	for _, c := range transformCases() {
		t.Run(c.name, func(t *testing.T) {
			r := replay(t, c.name, outputLimit[U128](), func(row replayCase) (string, error) {
				a := signedList(strings.Split(row[1], ";")[0])
				out := make([]big.Int, replayArg[uint64](t, row, 1))
				err := c.f(a, out)
				if err != nil {
					return "", err
				}
				return transformText(out[:len(a)]), nil
			})
			t.Logf("%s: %+v", c.name, r)
			checkReplay(t, r, replayReport{Rows: 13, ErrorRows: c.errs})
		})
	}
}

func TestBinomialTransformMobiusTransformInversesUndoTheTransforms(t *testing.T) {
	for variant := 0; variant < 3; variant++ {
		a := make([]big.Int, 40)
		for i := range a {
			n := int64(i)
			if variant == 1 && i%2 == 1 {
				n = -n
			}
			if variant == 2 {
				n = (n * 23) % 997
			}
			a[i].SetInt64(n)
		}
		for _, pair := range [][2]transformFunc{{BinomialTransform, InverseBinomialTransform}, {MobiusTransform, InverseMobiusTransform}} {
			image, back := make([]big.Int, len(a)), make([]big.Int, len(a))
			require(t, pair[0](a, image) == nil && pair[1](image, back) == nil, "round trip")
			require(t, transformText(back) == transformText(a), "inverse variant %d", variant)
		}
	}
}

func TestBinomialTransformOfOnesIsPowersOfTwo(t *testing.T) {
	a := make([]big.Int, 30)
	for i := range a {
		a[i].SetInt64(1)
	}
	out := make([]big.Int, len(a))
	require(t, BinomialTransform(a, out) == nil, "ones")
	for i := range out {
		want := new(big.Int).Lsh(big.NewInt(1), uint(i))
		require(t, out[i].Cmp(want) == 0, "power %d", i)
	}
}

func TestMobiusTransformOfOnesIsOneThenZeros(t *testing.T) {
	a := make([]big.Int, 30)
	for i := range a {
		a[i].SetInt64(1)
	}
	out := make([]big.Int, len(a))
	require(t, MobiusTransform(a, out) == nil, "ones")
	for i := range out {
		want := int64(0)
		if i == 0 {
			want = 1
		}
		require(t, out[i].Cmp(big.NewInt(want)) == 0, "mobius ones %d", i)
	}
}

func TestBinomialTransformMobiusTransformALongerOutputKeepsItsTail(t *testing.T) {
	for _, a := range [][]big.Int{nil, signedList("[3,-5,8,1]")} {
		for _, c := range transformCases() {
			before := transformText(a)
			exact, out := make([]big.Int, len(a)), make([]big.Int, len(a)+2)
			minimum := new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))
			out[len(a)].Sub(new(big.Int).Neg(minimum), big.NewInt(1))
			out[len(a)+1].Set(minimum)
			tail := transformText(out[len(a):])
			require(t, c.f(a, exact) == nil && c.f(a, out) == nil, "%s tail", c.name)
			require(t, transformText(out[:len(a)]) == transformText(exact) && transformText(out[len(a):]) == tail && transformText(a) == before, "%s preservation", c.name)
		}
	}
}

func TestBinomialTransformMobiusTransformInputCheckOrder(t *testing.T) {
	for _, c := range transformCases() {
		var invalid *InvalidInputError
		err := c.f(make([]big.Int, 129), nil)
		name := "out"
		if strings.Contains(c.name, "binomial") {
			name = "a"
		}
		require(t, errors.As(err, &invalid) && invalid.Name == name, "%s first check: %v", c.name, err)
		err = c.f(make([]big.Int, 1), nil)
		require(t, errors.As(err, &invalid) && invalid.Name == "out", "%s short: %v", c.name, err)
		require(t, c.f(nil, nil) == nil, "%s empty", c.name)
	}
}

func TestMobiusTransformMuInvertsTheConstantOne(t *testing.T) {
	for n := 1; n <= 64; n++ {
		sum := int8(0)
		for d := 1; d <= n; d++ {
			if n%d == 0 {
				sum += transformMu(n / d)
			}
		}
		want := int8(0)
		if n == 1 {
			want = 1
		}
		require(t, sum == want, "mu sum %d", n)
	}
	for _, c := range []struct {
		n    int
		want int8
	}{{1, 1}, {2, -1}, {4, 0}, {6, 1}, {30, -1}} {
		require(t, transformMu(c.n) == c.want, "mu %d", c.n)
	}
}

func TestBinomialTransformRowFollowsTheRecurrence(t *testing.T) {
	for _, n := range []int{10, 127} {
		coeff := big.NewInt(1)
		for k := 0; k <= n; k++ {
			want := new(big.Int).Binomial(int64(n), int64(k))
			require(t, coeff.Cmp(want) == 0 && coeff.BitLen() <= 127, "coefficient %d,%d", n, k)
			if k < n {
				next, err := transformNextBinomial(coeff, n, k)
				require(t, err == nil, "next coefficient")
				coeff = next
			}
		}
	}
}

func TestBinomialTransformTermMultipliesThenNegatesThenAdds(t *testing.T) {
	for _, negate := range []bool{false, true} {
		got, err := transformAddTerm(big.NewInt(4), big.NewInt(3), big.NewInt(5), negate)
		want := int64(19)
		if negate {
			want = -11
		}
		require(t, err == nil && got.Int64() == want, "term negate=%v", negate)
	}
	bigValue := new(big.Int).Lsh(big.NewInt(1), 126)
	_, err := transformAddTerm(new(big.Int), big.NewInt(2), bigValue, true)
	require(t, errors.Is(err, ErrOverflow), "product checked before negation")
	got, err := transformAddTerm(new(big.Int), big.NewInt(1), bigValue, true)
	require(t, err == nil && got.Cmp(new(big.Int).Neg(bigValue)) == 0, "negate")
	minimum := new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))
	_, err = transformAddTerm(big.NewInt(-1), new(big.Int).Lsh(big.NewInt(1), 127), new(big.Int), false)
	require(t, errors.Is(err, ErrOverflow), "coefficient conversion precedes zero product")
	_, err = transformAddTerm(big.NewInt(-1), big.NewInt(1), minimum, true)
	require(t, errors.Is(err, ErrOverflow), "negation checked before canceling sum")
}

func TestMobiusTransformMuTermSkipsZeroAndNegatesMinusOne(t *testing.T) {
	for _, c := range []struct {
		sign int8
		want int64
	}{{0, 5}, {1, 12}, {-1, -2}} {
		got, err := transformAddMuTerm(big.NewInt(5), big.NewInt(7), c.sign)
		require(t, err == nil && got.Int64() == c.want, "mu term %d", c.sign)
	}
	minimum := new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))
	_, err := transformAddMuTerm(new(big.Int), minimum, -1)
	require(t, errors.Is(err, ErrOverflow), "minimum negation")
	got, err := transformAddMuTerm(big.NewInt(5), minimum, 0)
	require(t, err == nil && got.Int64() == 5, "skip minimum")
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"totient": Totient, "mobius": Mobius, "divisor_count": DivisorCount, "divisor_sigma": DivisorSigma[U128], "omega": Omega, "big_omega": BigOmega,
		"fibonacci": Fibonacci[U128], "lucas": Lucas[U128], "fibonacci_into": FibonacciInto[U128], "fibonacci_index": FibonacciIndex,
		"binomial": Binomial[U128], "catalan": Catalan[U128], "bell": Bell[U128], "stirling1": Stirling1[U128], "stirling2": Stirling2[U128],
		"factorial": Factorial[U128], "double_factorial": DoubleFactorial[U128], "subfactorial": Subfactorial[U128], "polygonal": Polygonal[U128], "pyramidal": Pyramidal[U128], "polygonal_index": PolygonalIndex,
		"euler_transform": EulerTransform, "inverse_euler_transform": InverseEulerTransform, "berlekamp_massey": BerlekampMassey,
		"guess_linear_recurrence": GuessLinearRecurrence, "linear_recurrence_nth": LinearRecurrenceNth, "linear_recurrence_nth_mod": LinearRecurrenceNthMod,
		"partitions_into": PartitionsInto[U128], "distinct_partitions_into": DistinctPartitionsInto[U128],
		"is_prime": IsPrime, "next_prime": NextPrime, "prev_prime": PrevPrime, "primes_into": PrimesInto, "nth_prime": NthPrime,
		"binomial_transform": BinomialTransform, "inverse_binomial_transform": InverseBinomialTransform, "mobius_transform": MobiusTransform, "inverse_mobius_transform": InverseMobiusTransform,
	}
	source, err := repoFile(t, "src/lib.rs"), error(nil)
	require(t, err == nil, "read Rust exports: %v", err)
	exports := make([]string, 0, len(ports))
	for _, match := range regexp.MustCompile(`(?s)pub use [a-z_]+::(.*?);`).FindAllStringSubmatch(string(source), -1) {
		for _, name := range strings.FieldsFunc(match[1], func(r rune) bool { return strings.ContainsRune("{}, \n\t\r", r) }) {
			if name != "Error" && name != "Uint" && name != "ExactNumber" && name != "Fraction" {
				exports = append(exports, name)
			}
		}
	}
	names := make([]string, 0, len(ports))
	for name, f := range ports {
		require(t, reflect.ValueOf(f).Kind() == reflect.Func && !reflect.ValueOf(f).IsNil(), "%s is a function", name)
		names = append(names, name)
	}
	slices.Sort(exports)
	slices.Sort(names)
	require(t, len(names) == 38 && slices.Equal(exports, names), "Rust exports %v; Go ports %v", exports, names)
}
