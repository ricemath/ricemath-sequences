// SVERIF fix R3-3 (finding F2): the Go surface replays the fresh oracle points, its typed errors
// match exactly one sentinel, its exported functions are the 38 names of the Rust crate, and its
// Overflow limits are the limits that the oracle rows (replayed by Rust in tests/sverif.rs) fix.
package sequences

import (
	"errors"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"math/big"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
	"unicode"

	"ricemath.com/sequences/internal/fixture"
)

const freshRel = "tests/sverif/generated/fresh_points.tsv"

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
	source, err := repoFile(t, "src/lib.rs"), error(nil)
	require(t, err == nil, "read Rust exports: %v", err)
	exports := make([]string, 0, 38)
	for _, match := range regexp.MustCompile(`(?s)pub use [a-z_]+::(.*?);`).FindAllStringSubmatch(string(source), -1) {
		for _, name := range strings.FieldsFunc(match[1], func(r rune) bool { return strings.ContainsRune("{}, \n\t\r", r) }) {
			if name != "Error" && name != "Uint" && name != "ExactNumber" && name != "Fraction" {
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
	table, err := fixture.Read(repoPath(t, freshRel))
	require(t, err == nil, "fresh_points.tsv: %v", err)
	rows := map[string]int{}
	for _, c := range table.Rows {
		rows[c[0]]++
	}
	replayFixture, replayCounts, replayedRows = repoPath(t, freshRel), false, map[string]int{}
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
				require(t, errors.Is(s, c.want), "%T %v matches %v", c.err, c.err, s)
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

// namedPorts holds the functions of docs/expansion/named-numbers-and-prime-count.md. The Rust
// crate does not re-export them at its root, so the root-name checks leave them out;
// named_numbers_test.go tests them.
var namedPorts = map[string]bool{
	"motzkin": true, "schroeder_large": true, "schroeder_small": true, "zigzag": true,
	"zigzag_work_len": true, "bernoulli": true, "genocchi": true, "prime_count": true,
	"prime_count_work_len": true,
	// docs/expansion/factor-and-wide-primes.md; factor_test.go tests them.
	"is_prime_u128": true, "factor": true, "factor_u128": true, "radical": true, "abc_quality": true,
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
				if !namedPorts[snake(f.Name.Name)] {
					exported = append(exported, snake(f.Name.Name))
				}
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
	for _, path := range []string{valuesPath, repoPath(t, freshRel)} {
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

// partitionCounts returns p(0..n) (distinct=false) or q(0..n) (distinct=true) with math/big.
func partitionCounts(n int, distinct bool) []*big.Int {
	p := make([]*big.Int, n+1)
	for i := range p {
		p[i] = new(big.Int)
	}
	p[0].SetInt64(1)
	for part := 1; part <= n; part++ {
		if distinct {
			for m := n; m >= part; m-- {
				p[m].Add(p[m], p[m-part])
			}
			continue
		}
		for m := part; m <= n; m++ {
			p[m].Add(p[m], p[m-part])
		}
	}
	return p
}

func partitionLimit[T Uint[T]](t *testing.T, name string, f func([]T) error, distinct bool) {
	t.Helper()
	maxValue := toBig(typeLimit(reflect.TypeFor[T]()))
	size := 64
	for ; f(make([]T, size)) == nil; size *= 2 {
		require(t, size < 1<<14, "%s: no Overflow", name)
	}
	low, high := size/2, size
	for high-low > 1 {
		mid := (low + high) / 2
		if f(make([]T, mid)) == nil {
			low = mid
		} else {
			high = mid
		}
	}
	err := f(make([]T, high))
	require(t, errors.Is(err, ErrOverflow), "%s(%d): %v", name, high, err)
	counts := partitionCounts(high-1, distinct)
	require(t, counts[high-2].Cmp(maxValue) <= 0 && counts[high-1].Cmp(maxValue) > 0, "%s %T: first Overflow length %d is not the exact limit", name, *new(T), high)
}

// D5.20 (Go part, D3.10): Given the Go partition prefixes, when the first Overflow length is
// found, then it is the first length whose last exact value is above the type maximum (the Rust rule).
func TestGoPartitionLimitsEqualExactLimits(t *testing.T) {
	partitionLimit(t, "partitions_into", PartitionsInto[U64], false)
	partitionLimit(t, "distinct_partitions_into", DistinctPartitionsInto[U64], true)
	partitionLimit(t, "partitions_into", PartitionsInto[U128], false)
	partitionLimit(t, "distinct_partitions_into", DistinctPartitionsInto[U128], true)
}

// D5.14: Given the Go package, when its imports are read, then no file imports cgo or a module
// outside the standard library, and go.mod has no require line.
func TestGoHasNoCgoAndNoDependency(t *testing.T) {
	fset := token.NewFileSet()
	files := 0
	for _, dir := range []string{".", "internal/fixture"} {
		entries, err := os.ReadDir(dir)
		require(t, err == nil, "read %s: %v", dir, err)
		for _, e := range entries {
			if e.IsDir() || !strings.HasSuffix(e.Name(), ".go") {
				continue
			}
			file, err := parser.ParseFile(fset, dir+"/"+e.Name(), nil, parser.ImportsOnly)
			require(t, err == nil, "parse %s: %v", e.Name(), err)
			files++
			for _, spec := range file.Imports {
				path := strings.Trim(spec.Path.Value, `"`)
				local := strings.HasPrefix(path, "ricemath.com/sequences")
				require(t, path != "C" && (local || !strings.Contains(strings.SplitN(path, "/", 2)[0], ".")), "%s imports %s", e.Name(), path)
			}
		}
	}
	mod, err := os.ReadFile("go.mod")
	require(t, err == nil && files > 0 && !regexp.MustCompile(`(?m)^require`).Match(mod), "go.mod: %v", err)
}

// rustParams maps each public Rust function to its argument names in order.
func rustParams(t *testing.T) map[string][]string {
	t.Helper()
	entries, err := fs.ReadDir(repoDir(t, "src"), ".")
	require(t, err == nil, "read src: %v", err)
	params := map[string][]string{}
	signature := regexp.MustCompile(`(?s)\npub fn ([a-z0-9_]+)(?:<[^(]*>)?\((.*?)\)`)
	for _, e := range entries {
		// Generated forms follow their plain functions in separate binding tasks.
		if e.IsDir() || !strings.HasSuffix(e.Name(), ".rs") {
			continue
		}
		source, err := fs.ReadFile(repoDir(t, "src"), e.Name())
		require(t, err == nil, "read %s: %v", e.Name(), err)
		for _, m := range signature.FindAllStringSubmatch(string(source), -1) {
			names := make([]string, 0)
			for _, arg := range strings.Split(m[2], ",") {
				if name, _, ok := strings.Cut(strings.TrimSpace(arg), ":"); ok {
					names = append(names, strings.TrimPrefix(strings.TrimSpace(name), "mut "))
				}
			}
			params[m[1]] = names
		}
	}
	return params
}

// D5.21 (Go part): Given each exported Go function, when its parameter names are read, then they
// are the Rust argument names in the Rust order (Go adds no parameter and drops none).
func TestGoArgumentOrderEqualsRust(t *testing.T) {
	rust := rustParams(t)
	entries, err := os.ReadDir(".")
	require(t, err == nil, "read package: %v", err)
	fset := token.NewFileSet()
	checked := 0
	for _, e := range entries {
		if e.IsDir() || !strings.HasSuffix(e.Name(), ".go") || strings.HasSuffix(e.Name(), "_test.go") {
			continue
		}
		file, err := parser.ParseFile(fset, e.Name(), nil, parser.SkipObjectResolution)
		require(t, err == nil, "parse %s: %v", e.Name(), err)
		for _, d := range file.Decls {
			f, ok := d.(*ast.FuncDecl)
			if !ok || f.Recv != nil || !f.Name.IsExported() {
				continue
			}
			names := make([]string, 0)
			for _, field := range f.Type.Params.List {
				for _, n := range field.Names {
					names = append(names, n.Name)
				}
			}
			if namedPorts[snake(f.Name.Name)] {
				continue
			}
			want, found := rust[snake(f.Name.Name)]
			require(t, found && slices.Equal(names, want), "%s: Go %v, Rust %v", f.Name.Name, names, want)
			checked++
		}
	}
	require(t, checked == 38, "checked %d functions", checked)
}
