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
		WorstError                               *big.Rat
	}
	replayTesting interface {
		Helper()
		Errorf(string, ...any)
		Fatalf(string, ...any)
	}
	replayCase = []string
)

// valuesPath is the default replay table; replayFixture is switched to the fresh SVERIF table by
// TestFreshPointsReplayEqualsOracle, which also turns off the values.tsv row counts.
const valuesPath = "../tests/fixtures/values.tsv"

var (
	replayFixture = valuesPath
	replayCounts  = true
	replayedRows  = map[string]int{}
)

// read validates the columns and each list argument as signed 128-bit integers.
func read(t replayTesting) []replayCase {
	t.Helper()
	table, err := fixture.Read(replayFixture)
	require(t, err == nil, "%s: %v", replayFixture, err)
	require(t, strings.Join(table.Columns, "\t") == "function\targs\terror\to\tx", "%s: columns", replayFixture)
	for _, c := range table.Rows {
		for _, a := range strings.Split(c[1], ";") {
			if strings.HasPrefix(a, "[") {
				validateList(t, a)
			}
		}
	}
	return table.Rows
}

func validateList(t replayTesting, a string) {
	require(t, strings.HasSuffix(a, "]"), "bad list %q", a)
	if a == "[]" {
		return
	}
	for _, s := range strings.Split(a[1:len(a)-1], ",") {
		n, ok := new(big.Int).SetString(s, 10)
		require(t, ok && (n.BitLen() <= 127 || n.Cmp(new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))) == 0), "bad i128 list item %q", s)
	}
}

func replayArg[T ~uint32 | ~uint64](t replayTesting, c replayCase, i int) T {
	arg := strings.Split(c[1], ";")[i]
	n, err := strconv.ParseUint(arg, 10, reflect.TypeFor[T]().Bits())
	require(t, err == nil, "bad argument %q: %v", arg, err)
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
	case r.Kind() == reflect.Struct:
		parts := make([]string, r.NumField())
		for i := range parts {
			parts[i] = output(r.Field(i).Interface())
		}
		return strings.Join(parts, ";")
	case r.Kind() == reflect.Slice || r.Kind() == reflect.Array:
		parts := make([]string, r.Len())
		for i := range parts {
			parts[i] = output(r.Index(i).Interface())
		}
		return "[" + strings.Join(parts, ",") + "]"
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
			if other.Hi < limit.Hi || other.Hi == limit.Hi && other.Lo < limit.Lo {
				limit = other
			}
		}
	}
	return limit
}

func errorText(err error) string {
	var e *InvalidInputError
	switch {
	case errors.As(err, &e):
		return "InvalidInput:" + e.Name
	case errors.Is(err, ErrOverflow):
		return "Overflow"
	case errors.Is(err, ErrNoValue):
		return "NoValue"
	default:
		return err.Error()
	}
}

// replay accepts arbitrary argument shapes through a closure; wrappers pass function values.
// All failures are collected in one Errorf beginning with "failed rows".
func replay[R any](t replayTesting, name string, limit U128, f func(replayCase) (R, error)) replayReport {
	t.Helper()
	report := replayReport{}
	failures := make([]string, 0)
	for _, c := range read(t) {
		if c[0] != name {
			continue
		}
		report.Rows++
		got, err := f(c)
		want, actual := c[3], output(got)
		wantError := c[2] != "-"
		if wantError {
			report.ErrorRows++
			want = c[2]
		} else if n := largest(c[3]); n == nil || n.Cmp(toBig(limit)) > 0 {
			report.TypeOverflowRows++
			want, wantError = "Overflow", true
		}
		if err != nil {
			actual = errorText(err)
		}
		if !wantError && err == nil && c[4] != "-" {
			report.XRows++
		}
		if actual == want && (err != nil) == wantError && (err != nil || c[4] == "-" || actual == c[4]) {
			continue
		}
		failures = append(failures, fmt.Sprintf("%s(%s): got %s, want %s (X=%s)", name, c[1], actual, want, c[4]))
		updateWorst(&report, actual, want, c[4])
	}
	replayedRows[name] += report.Rows
	if report.Rows == 0 {
		failures = append(failures, "no rows of "+name)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return report
}

func updateWorst(report *replayReport, actual string, references ...string) {
	for _, reference := range references {
		a, ok := new(big.Rat).SetString(actual)
		b, valid := new(big.Rat).SetString(reference)
		if ok && valid {
			a.Sub(a, b).Abs(a)
			if a.Sign() != 0 && (report.WorstError == nil || a.Cmp(report.WorstError) > 0) {
				report.WorstError = a
			}
		}
	}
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
		require(t, len(capture.messages) == 1 && strings.HasPrefix(capture.messages[0], "failed rows") && report.WorstError != nil, "perturbation %g was not rejected: %+v", delta, report)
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
		require(t, len(capture.messages) == 1 && strings.HasPrefix(capture.messages[0], "failed rows"), "accepted %s", name)
	}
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
		got := output(c.v)
		require(t, got == c.want, "output: %s, want %s", got, c.want)
	}
	limit := U128{Lo: ^uint64(0)}
	require(t, outputLimit[[]U64]() == limit && outputLimit[*U64]() == limit && outputLimit[struct {
		A U128
		B U64
	}]() == limit && largest("none;[-7,5]").Uint64() == 7, "type or magnitude rule")
}
