// Replay of ../tests/generated/named_numbers.tsv (read in place), exact, no tolerance.
package sequences

import (
	"errors"
	"math"
	"math/big"
	"os"
	"strconv"
	"strings"
	"testing"
)

type namedRow struct {
	n   int
	u32 uint32
	u64 uint64
	v   string
}

func namedTable(t *testing.T) map[string][]namedRow {
	t.Helper()
	data, err := os.ReadFile("../tests/generated/named_numbers.tsv")
	if err != nil {
		t.Fatal(err)
	}
	out := map[string][]namedRow{}
	for i, l := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(l, "#") || strings.HasPrefix(l, "function\t") {
			continue
		}
		f := strings.Split(l, "\t")
		if len(f) != 3 {
			t.Fatalf("line %d: %q", i, l)
		}
		n, err := strconv.Atoi(f[1])
		wide, err2 := strconv.ParseUint(f[1], 10, 64)
		if err2 != nil {
			t.Fatal(err2)
		}
		var small uint32
		if wide <= math.MaxUint32 {
			small = uint32(wide)
		}
		if err != nil {
			t.Fatal(err)
		}
		out[f[0]] = append(out[f[0]], namedRow{n: n, u32: small, u64: wide, v: f[2]})
	}
	return out
}

func bigOf(v U128) *big.Int { return toBig(v) }

func signedBig(v I128) *big.Int {
	b := toBig(v.Magnitude)
	if v.Negative {
		b.Neg(b)
	}
	return b
}

func checkUint[T Uint[T]](t *testing.T, name string, rows []namedRow, f func(uint32) (T, error), limit *big.Int) {
	t.Helper()
	last := -1
	for _, r := range rows {
		want, _ := new(big.Int).SetString(r.v, 10)
		got, err := f(r.u32)
		if want.Cmp(limit) <= 0 {
			if err != nil || bigOf(got.ToU128()).Cmp(want) != 0 {
				t.Fatalf("%s(%d) = %v, %v; want %s", name, r.n, got, err, r.v)
			}
			last = r.n
		} else if !errors.Is(err, ErrOverflow) {
			t.Fatalf("%s(%d): want overflow, got %v", name, r.n, err)
		}
	}
	if last < 15 {
		t.Fatalf("%s: largest index %d", name, last)
	}
}

func TestNamedNumbersMatchReference(t *testing.T) {
	tab := namedTable(t)
	max64 := new(big.Int).SetUint64(^uint64(0))
	max128 := new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 128), big.NewInt(1))
	work := make([]U128, 400)
	for _, c := range []struct {
		name string
		f64  func(uint32) (U64, error)
		f128 func(uint32) (U128, error)
	}{
		{"motzkin", Motzkin[U64], Motzkin[U128]},
		{"schroeder_large", SchroederLarge[U64], SchroederLarge[U128]},
		{"schroeder_small", SchroederSmall[U64], SchroederSmall[U128]},
		{"zigzag", func(n uint32) (U64, error) { return Zigzag[U64](n, work) }, func(n uint32) (U128, error) { return Zigzag[U128](n, work) }},
	} {
		checkUint(t, c.name+" u64", tab[c.name], c.f64, max64)
		checkUint(t, c.name+" u128", tab[c.name], c.f128, max128)
	}
}

func TestBernoulliGenocchiMatchReference(t *testing.T) {
	tab := namedTable(t)
	work := make([]U128, 400)
	maxNum := new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 127), big.NewInt(1))
	minNum := new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))
	maxDen := new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 128), big.NewInt(1))
	good := 0
	for _, r := range tab["bernoulli"] {
		a, b, _ := strings.Cut(r.v, "/")
		num, _ := new(big.Int).SetString(a, 10)
		den, _ := new(big.Int).SetString(b, 10)
		got, err := Bernoulli(r.u32, work)
		if r.n > 38 && err != nil {
			if !errors.Is(err, ErrOverflow) {
				t.Fatalf("B_%d: want overflow, got %v", r.n, err)
			}
			continue
		}
		if num.Cmp(maxNum) <= 0 && num.Cmp(minNum) >= 0 && den.Cmp(maxDen) <= 0 && (r.n < 64 || r.n%2 == 1) {
			if err != nil || signedBig(got.Numerator).Cmp(num) != 0 || bigOf(got.Denominator).Cmp(den) != 0 {
				t.Fatalf("B_%d = %v, %v; want %s", r.n, got, err, r.v)
			}
			good = r.n
		} else if !errors.Is(err, ErrOverflow) {
			t.Fatalf("B_%d: want overflow, got %v", r.n, err)
		}
	}
	if good < 30 {
		t.Fatalf("bernoulli largest index %d", good)
	}
	if got, _ := Bernoulli(16, work); signedBig(got.Numerator).Int64() != -3617 || got.Denominator.Lo != 510 {
		t.Fatalf("B_16 = %v", got)
	}
}

func TestGenocchiMatchesReference(t *testing.T) {
	tab := namedTable(t)
	work := make([]U128, 400)
	maxNum := new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 127), big.NewInt(1))
	minNum := new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))
	good := 0
	for _, r := range tab["genocchi"] {
		want, _ := new(big.Int).SetString(r.v, 10)
		got, err := Genocchi(r.u32, work)
		if r.n > 38 && err != nil {
			if !errors.Is(err, ErrOverflow) {
				t.Fatalf("G_%d: want overflow, got %v", r.n, err)
			}
			continue
		}
		if want.Cmp(maxNum) <= 0 && want.Cmp(minNum) >= 0 && (r.n < 64 || r.n%2 == 1) {
			if err != nil || signedBig(got).Cmp(want) != 0 {
				t.Fatalf("G_%d = %v, %v; want %s", r.n, got, err, r.v)
			}
			good = r.n
		} else if !errors.Is(err, ErrOverflow) {
			t.Fatalf("G_%d: want overflow, got %v", r.n, err)
		}
	}
	if good < 30 {
		t.Fatalf("genocchi largest index %d", good)
	}
}

func TestPrimeCountMatchesReference(t *testing.T) {
	tab := namedTable(t)
	for _, r := range tab["prime_count"] {
		x := r.u64
		got, err := PrimeCount(x, make([]uint64, PrimeCountWorkLen(x)))
		if err != nil || strconv.FormatUint(got, 10) != r.v {
			t.Fatalf("PrimeCount(%d) = %d, %v; want %s", x, got, err, r.v)
		}
	}
	for _, r := range tab["prime_count_work_len"] {
		if strconv.Itoa(PrimeCountWorkLen(r.u64)) != r.v {
			t.Fatalf("PrimeCountWorkLen(%d)", r.n)
		}
	}
	for _, r := range tab["zigzag_work_len"] {
		if strconv.Itoa(ZigzagWorkLen(r.u32)) != r.v {
			t.Fatalf("ZigzagWorkLen(%d)", r.n)
		}
	}
}

func TestNamedNumbersShortWorkIsInvalid(t *testing.T) {
	var bad *InvalidInputError
	if _, err := Zigzag[U64](5, make([]U128, 11)); !errors.As(err, &bad) || bad.Name != "work" || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("zigzag: %v", err)
	}
	if _, err := Bernoulli(16, nil); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("bernoulli: %v", err)
	}
	if _, err := Genocchi(8, nil); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("genocchi: %v", err)
	}
	if _, err := PrimeCount(100, make([]uint64, 21)); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("prime count: %v", err)
	}
	if got, err := PrimeCount(1, nil); got != 0 || err != nil {
		t.Fatalf("prime count 1: %d %v", got, err)
	}
}
