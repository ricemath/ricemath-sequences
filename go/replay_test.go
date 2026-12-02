// Exact fixture replays: route O, output type overflow, error names, and route X.
// No tolerance is used: any difference fails, including a fractional perturbation.
package sequences

import (
	"errors"
	"fmt"
	"math/big"
	"reflect"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sequences-rust/go/internal/fixture"
)

type (
	replayReport struct {
		Rows, ErrorRows, TypeOverflowRows, XRows int
		WorstError                               string
	}
	replayTesting interface {
		Helper()
		Errorf(string, ...any)
		Fatalf(string, ...any)
	}
	replayCase struct {
		Function    string
		Args        []string
		Error, O, X string
	}
)

// read validates the columns and each list argument as signed 128-bit integers.
func read(t replayTesting) []replayCase {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatalf("values.tsv: %v", err)
		return nil
	}
	if strings.Join(table.Columns, "\t") != "function\targs\terror\to\tx" {
		t.Fatalf("values.tsv: columns")
		return nil
	}
	cases := make([]replayCase, 0, len(table.Rows))
	for _, r := range table.Rows {
		c := replayCase{r[0], strings.Split(r[1], ";"), r[2], r[3], r[4]}
		for _, a := range c.Args {
			if strings.HasPrefix(a, "[") {
				validateList(t, a)
			}
		}
		cases = append(cases, c)
	}
	return cases
}

func validateList(t replayTesting, a string) {
	if !strings.HasSuffix(a, "]") {
		t.Fatalf("bad list %q", a)
		return
	}
	if a == "[]" {
		return
	}
	for _, s := range strings.Split(a[1:len(a)-1], ",") {
		n, ok := new(big.Int).SetString(s, 10)
		if !ok || n.BitLen() > 127 && (n.Sign() >= 0 || n.Cmp(new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))) != 0) {
			t.Fatalf("bad i128 list item %q", s)
		}
	}
}

func replayArg[T ~uint32 | ~uint64](t replayTesting, c replayCase, i int) T {
	var zero T
	width := 64
	if reflect.TypeOf(zero).Bits() == 32 {
		width = 32
	}
	n, err := strconv.ParseUint(c.Args[i], 10, width)
	if err != nil {
		t.Fatalf("bad argument %q: %v", c.Args[i], err)
	}
	return T(n)
}

// largest matches the Rust token splitting and ignores nonnumeric output tokens.
func largest(field string) *big.Int {
	best := new(big.Int)
	for _, s := range strings.FieldsFunc(field, func(r rune) bool { return strings.ContainsRune(";,[]", r) }) {
		s = strings.TrimLeft(s, "-")
		if s == "" || strings.ContainsFunc(s, func(r rune) bool { return r < 48 || r > 57 }) {
			continue
		}
		n, _ := new(big.Int).SetString(s, 10)
		if n.BitLen() > 128 {
			return nil
		}
		if n.Cmp(best) > 0 {
			best = n
		}
	}
	return best
}

// output mirrors Out for integers, booleans, optional values, lists, and pairs.
func output(v any) string {
	if n, ok := v.(U128); ok {
		return toBig(n).String()
	}
	r := reflect.ValueOf(v)
	if !r.IsValid() {
		return "none"
	}
	switch {
	case r.Kind() == reflect.Pointer:
		if r.IsNil() {
			return "none"
		}
		return output(r.Elem().Interface())
	case r.Kind() == reflect.Slice || r.Kind() == reflect.Array || r.Kind() == reflect.Struct:
		count := r.Len
		item := r.Index
		sep, opening, closing := ",", "[", "]"
		if r.Kind() == reflect.Struct {
			count = r.NumField
			item = r.Field
			sep, opening, closing = ";", "", ""
		}
		parts := make([]string, count())
		for i := range parts {
			parts[i] = output(item(i).Interface())
		}
		return opening + strings.Join(parts, sep) + closing
	default:
		return fmt.Sprint(v)
	}
}
func outputLimit[R any]() U128 { return typeLimit(reflect.TypeFor[R]()) }
func typeLimit(t reflect.Type) U128 {
	if t == reflect.TypeFor[uint64]() || t == reflect.TypeFor[U64]() {
		return U128{Lo: ^uint64(0)}
	}
	if t.Kind() == reflect.Slice || t.Kind() == reflect.Array || t.Kind() == reflect.Pointer {
		return typeLimit(t.Elem())
	}
	limit := U128{Hi: ^uint64(0), Lo: ^uint64(0)}
	if t.Kind() == reflect.Struct && t != reflect.TypeFor[U128]() {
		for i := 0; i < t.NumField(); i++ {
			other := typeLimit(t.Field(i).Type)
			if toBig(other).Cmp(toBig(limit)) < 0 {
				limit = other
			}
		}
	}
	return limit
}

func errorMatches(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var e *InvalidInputError
		return errors.As(err, &e) && e.Name == name
	}
	return want == "Overflow" && errors.Is(err, ErrOverflow) || want == "NoValue" && errors.Is(err, ErrNoValue)
}

// replay accepts arbitrary argument shapes through a closure; wrappers pass function values.
// All failures are collected in one Errorf beginning with "failed rows".
func replay[R any](t replayTesting, name string, limit U128, f func(replayCase) (R, error)) replayReport {
	t.Helper()
	report := replayReport{}
	failures := make([]string, 0)
	worst := new(big.Rat)
	for _, c := range read(t) {
		if c.Function != name {
			continue
		}
		report.Rows++
		got, err := f(c)
		want := c.Error
		if want != "-" {
			report.ErrorRows++
		} else if n := largest(c.O); n == nil || n.Cmp(toBig(limit)) > 0 {
			report.TypeOverflowRows++
			want = "Overflow"
		}
		at := name + "(" + strings.Join(c.Args, ";") + ")"
		if len(at) > 160 {
			at = at[:160]
		}
		if want != "-" {
			if !errorMatches(want, err) {
				failures = append(failures, fmt.Sprintf("%s: want %s, got %v (%v)", at, want, got, err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: want %s, got %v", at, c.O, err))
			continue
		}
		y := output(got)
		if y != c.O {
			failures = append(failures, at+": route O: got "+y+", want "+c.O)
			worst = worstDifference(worst, y, c.O)
		}
		if c.X != "-" {
			report.XRows++
			if y != c.X {
				failures = append(failures, at+": route X: got "+y+", want "+c.X)
			}
		}
	}
	if worst.Sign() != 0 {
		report.WorstError = worst.RatString()
	}
	if report.Rows == 0 {
		failures = append(failures, "values.tsv: no rows of "+name)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return report
}

func replayUnary[R any](t *testing.T, name string, f func(uint64) (R, error)) replayReport {
	return replay(t, name, outputLimit[R](), func(c replayCase) (R, error) { return f(replayArg[uint64](t, c, 0)) })
}

func replaySigma[T Uint[T]](t *testing.T, f func(uint32, uint64) (T, error)) replayReport {
	return replay(t, "divisor_sigma", outputLimit[T](), func(c replayCase) (T, error) { return f(replayArg[uint32](t, c, 0), replayArg[uint64](t, c, 1)) })
}

// replayCapture observes expected failures without failing the enclosing guard test.
type replayCapture struct {
	*testing.T
	messages []string
}

func (c *replayCapture) Errorf(format string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, args...))
}

func TestReplayRejectsPerturbedSigma(t *testing.T) {
	for _, delta := range []float64{1e-6, 0x1p-40} {
		capture := &replayCapture{T: t}
		report := replay(capture, "divisor_sigma", outputLimit[U64](), func(c replayCase) (any, error) {
			v, err := DivisorSigma[U64](replayArg[uint32](t, c, 0), replayArg[uint64](t, c, 1))
			return float64(v) * (1 + delta), err
		})
		if len(capture.messages) != 1 || !strings.HasPrefix(capture.messages[0], "failed rows") || report.WorstError == "" {
			t.Fatalf("perturbation %g was not rejected: %+v", delta, report)
		}
	}
}

func TestReplayRejectsMissingRowsAndWrongErrors(t *testing.T) {
	for _, name := range []string{"missing_function", "totient"} {
		capture := &replayCapture{T: t}
		replay(capture, name, outputLimit[uint64](), func(c replayCase) (uint64, error) {
			n := replayArg[uint64](t, c, 0)
			if n == 0 {
				return 0, &InvalidInputError{Name: "k"}
			}
			return Totient(n)
		})
		if len(capture.messages) != 1 || !strings.HasPrefix(capture.messages[0], "failed rows") {
			t.Fatalf("accepted %s", name)
		}
	}
}

func worstDifference(worst *big.Rat, got, want string) *big.Rat {
	a, ok := new(big.Rat).SetString(got)
	b, valid := new(big.Rat).SetString(want)
	if ok && valid {
		a.Sub(a, b).Abs(a)
		if a.Cmp(worst) > 0 {
			return a
		}
	}
	return worst
}

func TestReplayOutputShapesAndTypeLimits(t *testing.T) {
	n := U64(7)
	for _, c := range []struct {
		v    any
		want string
	}{{U128{Hi: 1}, "18446744073709551616"}, {[]U64{1, 2}, "[1,2]"}, {[]int8{}, "[]"}, {struct {
		A U64
		B bool
	}{7, true}, "7;true"}, {&n, "7"}, {(*U64)(nil), "none"}} {
		if got := output(c.v); got != c.want {
			t.Fatalf("output: %s, want %s", got, c.want)
		}
	}
	limit := U128{Lo: ^uint64(0)}
	if outputLimit[[]U64]() != limit || outputLimit[*U64]() != limit || outputLimit[struct {
		A U128
		B U64
	}]() != limit || largest("none;[-7,5]").Uint64() != 7 {
		t.Fatal("type or magnitude rule")
	}
}
