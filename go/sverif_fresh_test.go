// SVERIF fix R3-3 (finding F2): the Go surface replays the fresh oracle points, its typed errors
// match exactly one sentinel, its exported functions are the 38 names of the Rust crate, and its
// Overflow limits are the limits that the oracle rows (replayed by Rust in tests/sverif.rs) fix.
package sequences

import (
	"errors"
	"go/ast"
	"go/parser"
	"go/token"
	"math/big"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
	"unicode"

	"github.com/ricemath/ricemath-sequences-rust/go/internal/fixture"
)

const freshPath = "../tests/sverif/generated/fresh_points.tsv"

// freshReplays are the replay tests of every module; each one replays its functions from replayFixture.
var freshReplays = []struct {
	name string
	run  func(*testing.T)
}{
	{"arithmetic", TestArithmeticReplays},
	{"berlekamp_massey", TestBerlekampMasseyReplayAndFixtureReproduction},
	{"combinatorial", TestBinomialCatalanBellStirling1Stirling2Replays},
	{"elementary", TestFactorialDoubleFactorialFibonacciLucasReplays},
	{"euler_transform", TestEulerTransformInverseEulerTransformReplays},
	{"guess", TestGuessLinearRecurrenceReplayAndFixtureReproduction},
	{"linear_recurrence_nth", TestLinearRecurrenceNthReplays},
	{"linear_recurrence_nth_mod", TestLinearRecurrenceNthModReplays},
	{"partitions", TestPartitionsIntoDistinctPartitionsIntoReplays},
	{"primes", TestIsPrimeNextPrimePrevPrimeNthPrimePrimesIntoReplays},
	{"transform", TestBinomialTransformInverseBinomialTransformMobiusTransformInverseMobiusTransformReplays},
}

// rustExports reads the public function names of the Rust crate from src/lib.rs.
func rustExports(t *testing.T) []string {
	t.Helper()
	source, err := os.ReadFile("../src/lib.rs")
	require(t, err == nil, "read Rust exports: %v", err)
	exports := make([]string, 0, 38)
	for _, match := range regexp.MustCompile(`(?s)pub use [a-z_]+::(.*?);`).FindAllStringSubmatch(string(source), -1) {
		for _, name := range strings.FieldsFunc(match[1], func(r rune) bool { return strings.ContainsRune("{}, \n\t\r", r) }) {
			if name != "Error" && name != "Uint" {
				exports = append(exports, name)
			}
		}
	}
	slices.Sort(exports)
	return exports
}

// D5.15: Given the fresh TSV, when the Go replay runs, then each row equals the O column (and X
// when given) or its error kind; an O above the Go output type is Overflow.
func TestFreshPointsReplayEqualsOracle(t *testing.T) {
	table, err := fixture.Read(freshPath)
	require(t, err == nil, "fresh_points.tsv: %v", err)
	rows := map[string]int{}
	for _, c := range table.Rows {
		rows[c[0]]++
	}
	replayFixture, replayCounts, replayedRows = freshPath, false, map[string]int{}
	defer func() { replayFixture, replayCounts, replayedRows = valuesPath, true, map[string]int{} }()
	for _, r := range freshReplays {
		t.Run(r.name, r.run)
	}
	names := make([]string, 0, len(rows))
	for name, n := range rows {
		names = append(names, name)
		got := replayedRows[name]
		require(t, got > 0 && got%n == 0, "%s: %d fresh rows, %d replayed", name, n, got)
	}
	slices.Sort(names)
	require(t, slices.Equal(names, rustExports(t)), "fresh functions %v", names)
	for name := range replayedRows {
		require(t, rows[name] > 0, "%s replayed but has no fresh row", name)
	}
}

// D5.13: Given each typed Go error, when errors.Is is called with each sentinel, then exactly one
// sentinel matches.
func TestTypedErrorsMatchExactlyOneSentinel(t *testing.T) {
	sentinels := []error{ErrInvalidInput, ErrOverflow, ErrNoValue}
	_, overflow := Factorial[U64](^uint32(0))
	_, invalid := Totient(0)
	cases := []struct {
		err  error
		want error
	}{
		{&InvalidInputError{Name: "n", Reason: "r"}, ErrInvalidInput},
		{&OverflowError{Reason: "r"}, ErrOverflow},
		{&NoValueError{Reason: "r"}, ErrNoValue},
		{overflow, ErrOverflow},
		{invalid, ErrInvalidInput},
	}
	for _, c := range cases {
		matched := 0
		for _, s := range sentinels {
			if errors.Is(c.err, s) {
				matched++
				require(t, s == c.want, "%T %v matches %v", c.err, c.err, s)
			}
		}
		require(t, matched == 1, "%T %v matches %d sentinels", c.err, c.err, matched)
	}
	for i, a := range sentinels {
		for j, b := range sentinels {
			require(t, errors.Is(a, b) == (i == j), "sentinel %v is %v", a, b)
		}
	}
}

// snake converts an exported Go name to the Rust snake-case name.
func snake(name string) string {
	var b strings.Builder
	for i, r := range name {
		if unicode.IsUpper(r) {
			if i > 0 {
				b.WriteByte('_')
			}
			r = unicode.ToLower(r)
		}
		b.WriteRune(r)
	}
	return b.String()
}

// D5.12: Given the Go package, when its exported functions are counted, then there are the 38
// names of the Rust crate.
func TestExportedFunctionsAreTheRustNames(t *testing.T) {
	entries, err := os.ReadDir(".")
	require(t, err == nil, "read package: %v", err)
	fset := token.NewFileSet()
	exported := make([]string, 0, 38)
	for _, e := range entries {
		name := e.Name()
		if e.IsDir() || !strings.HasSuffix(name, ".go") || strings.HasSuffix(name, "_test.go") {
			continue
		}
		file, err := parser.ParseFile(fset, name, nil, parser.SkipObjectResolution)
		require(t, err == nil, "parse %s: %v", name, err)
		for _, d := range file.Decls {
			if f, ok := d.(*ast.FuncDecl); ok && f.Recv == nil && f.Name.IsExported() {
				exported = append(exported, snake(f.Name.Name))
			}
		}
	}
	slices.Sort(exported)
	rust := rustExports(t)
	require(t, len(rust) == 38 && len(exported) == 38 && slices.Equal(exported, rust), "Go exports %v; Rust exports %v", exported, rust)
	require(t, snake("LinearRecurrenceNthMod") == "linear_recurrence_nth_mod" && snake("Stirling1") == "stirling1", "snake rule")
}

// oracleRows returns the one-argument rows of name from values.tsv and the fresh TSV.
func oracleRows(t *testing.T, name string) []replayCase {
	t.Helper()
	out := make([]replayCase, 0)
	for _, path := range []string{valuesPath, freshPath} {
		table, err := fixture.Read(path)
		require(t, err == nil, "%s: %v", path, err)
		for _, c := range table.Rows {
			if c[0] == name && !strings.Contains(c[1], ";") {
				out = append(out, c)
			}
		}
	}
	return out
}

// checkLimit finds the first Overflow index of f and checks it against every oracle row of name:
// rows below the limit fit the type, rows at or above it are Overflow or above the type maximum,
// and the oracle holds the rows at limit-1 and at limit. Rust replays the same rows with the
// same type rule (tests/common/mod.rs, tests/sverif.rs), so the Rust limit is this limit.
func checkLimit[T Uint[T]](t *testing.T, name string, f func(uint32) (T, error)) {
	t.Helper()
	limit := uint32(0)
	for ; ; limit++ {
		require(t, limit < 1000, "%s: no Overflow below 1000", name)
		if _, err := f(limit); err != nil {
			require(t, errors.Is(err, ErrOverflow), "%s(%d): %v", name, limit, err)
			break
		}
	}
	maxValue := toBig(typeLimit(reflect.TypeFor[T]()))
	below, at := false, false
	for _, c := range oracleRows(t, name) {
		n := replayArg[uint32](t, c, 0)
		fits := false
		if c[2] == "-" {
			v, ok := new(big.Int).SetString(c[3], 10)
			require(t, ok, "%s(%d): O %q", name, n, c[3])
			fits = v.Cmp(maxValue) <= 0
		} else {
			require(t, c[2] == "Overflow", "%s(%d): error %s", name, n, c[2])
		}
		require(t, fits == (n < limit), "%s %T: limit %d, oracle row %d fits=%v", name, *new(T), limit, n, fits)
		below = below || n+1 == limit
		at = at || n == limit
	}
	require(t, below && at, "%s %T: oracle has no row at limit %d (below=%v at=%v)", name, *new(T), limit, below, at)
}

func overflowLimits[T Uint[T]](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name string
		f    func(uint32) (T, error)
	}{
		{"fibonacci", Fibonacci[T]},
		{"lucas", Lucas[T]},
		{"catalan", Catalan[T]},
		{"bell", Bell[T]},
		{"factorial", Factorial[T]},
		{"double_factorial", DoubleFactorial[T]},
		{"subfactorial", Subfactorial[T]},
	} {
		checkLimit(t, c.name, c.f)
	}
}

// D5.20 and D5.21 (Go part): Given the Go scalar families, when the first Overflow index is
// found for u64 and u128, then it is the limit that the oracle rows replayed by Rust fix.
func TestGoOverflowLimitsEqualRustLimits(t *testing.T) {
	overflowLimits[U64](t)
	overflowLimits[U128](t)
}
