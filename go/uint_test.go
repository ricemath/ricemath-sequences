// Tests of exact unsigned conversions, fixture values, and buffer length checks.
package sequences

import (
	"errors"
	"math"
	"math/big"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sequences-rust/go/internal/fixture"
)

func TestUintFitRefusesAValueAboveTheType(t *testing.T) {
	max64 := U128{Lo: math.MaxUint64}
	max128 := U128{Hi: math.MaxUint64, Lo: math.MaxUint64}
	if got, err := fit[U64](max64, "r"); err != nil || got != U64(math.MaxUint64) {
		t.Fatalf("fit maximum U64 = %v, %v", got, err)
	}
	got, err := fit[U64](U128{Hi: 1}, "r")
	var overflow *OverflowError
	if got != 0 || !errors.Is(err, ErrOverflow) || !errors.As(err, &overflow) || overflow.Reason != "r" {
		t.Fatalf("fit above U64 = %v, %v", got, err)
	}
	if got, err := fit[U128](max128, "r"); err != nil || got != max128 {
		t.Fatalf("fit maximum U128 = %v, %v", got, err)
	}
	if got := U64(7).ToU128(); got != (U128{Lo: 7}) {
		t.Fatalf("widen = %v", got)
	}
}

func TestUintConversions(t *testing.T) {
	for _, value := range []U128{{}, {Lo: 1}, {Lo: math.MaxUint64}, {Hi: 1}, {Hi: math.MaxUint64, Lo: math.MaxUint64}} {
		wide, ok := (U128{}).FromU128(value)
		if !ok || wide.ToU128() != value {
			t.Fatalf("U128 round trip of %v = %v, %v", value, wide, ok)
		}
		narrow, ok := U64(0).FromU128(value)
		if ok != (value.Hi == 0) {
			t.Fatalf("U64 conversion of %v: %v", value, ok)
		}
		if ok && narrow.ToU128() != value || !ok && narrow != 0 {
			t.Fatalf("U64 conversion of %v = %v, %v", value, narrow, ok)
		}
	}
}

func TestUintCheckLen(t *testing.T) {
	for _, tc := range []struct{ length, need int }{{0, 0}, {0, 1}, {2, 3}, {3, 3}, {4, 3}} {
		err := checkLen("out", tc.length, tc.need)
		if tc.length >= tc.need {
			if err != nil {
				t.Fatalf("checkLen(%v): %v", tc, err)
			}
			continue
		}
		var invalid *InvalidInputError
		if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Name != "out" || invalid.Reason != "buffer too short" {
			t.Fatalf("checkLen(%v): %v", tc, err)
		}
	}
}

func TestUintFixtureConversions(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var values, overflows int
	for _, row := range table.Rows {
		if row[table.Col("error")] != "-" {
			continue
		}
		for _, token := range strings.FieldsFunc(row[table.Col("o")], func(r rune) bool {
			return r == '[' || r == ']' || r == ',' || r == ';'
		}) {
			n, ok := new(big.Int).SetString(token, 10)
			if !ok || n.Sign() < 0 || n.BitLen() > 128 {
				continue
			}
			value := U128{Hi: new(big.Int).Rsh(new(big.Int).Set(n), 64).Uint64(), Lo: n.Uint64()}
			wide, err := fit[U128](value, "fixture value")
			if err != nil || wide.ToU128() != value {
				t.Fatalf("U128 fixture %s: %v, %v", token, wide, err)
			}
			narrow, err := fit[U64](value, "fixture value")
			if n.IsUint64() {
				if err != nil || uint64(narrow) != n.Uint64() {
					t.Fatalf("U64 fixture %s: %v, %v", token, narrow, err)
				}
			} else {
				overflows++
				if !errors.Is(err, ErrOverflow) {
					t.Fatalf("U64 fixture %s: expected overflow, got %v", token, err)
				}
			}
			values++
		}
	}
	if values == 0 || overflows == 0 {
		t.Fatal("fixture replay did not exercise values and narrowing overflow")
	}
	t.Logf("Uint U128 conversion replay: values=%d", values)
	t.Logf("Uint U64 conversion replay: values=%d, type-overflow=%d", values, overflows)
}
