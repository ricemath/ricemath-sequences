package sequences

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sequences-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-sequences-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration")
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must not exist: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "n", Reason: "outside domain"}
	overflow := &OverflowError{Reason: "result too large"}
	absent := &NoValueError{Reason: "no prime below 2"}
	cases := []struct {
		value    error
		sentinel error
		text     string
	}{
		{invalid, ErrInvalidInput, "invalid input n: outside domain"},
		{overflow, ErrOverflow, "overflow: result too large"},
		{absent, ErrNoValue, "no value: no prime below 2"},
	}
	for _, tc := range cases {
		wrapped := fmt.Errorf("wrapped: %w", tc.value)
		if tc.value.Error() != tc.text {
			t.Errorf("text = %q, want %q", tc.value.Error(), tc.text)
		}
		for _, sentinel := range []error{ErrInvalidInput, ErrOverflow, ErrNoValue} {
			if errors.Is(wrapped, sentinel) != errors.Is(sentinel, tc.sentinel) {
				t.Errorf("wrong sentinel match: %v, %v", wrapped, sentinel)
			}
		}
	}
	var gotInvalid *InvalidInputError
	var gotOverflow *OverflowError
	var gotAbsent *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("invalid input fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", overflow), &gotOverflow) || *gotOverflow != *overflow {
		t.Fatal("overflow fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", absent), &gotAbsent) || *gotAbsent != *absent {
		t.Fatal("no value fields lost")
	}
}

func TestFixtureRead(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	columns := []string{"function", "args", "error", "o", "x"}
	if len(table.Rows) != 2698 || !reflect.DeepEqual(table.Columns, columns) {
		t.Fatalf("unexpected fixture: %d rows, %v", len(table.Rows), table.Columns)
	}
	for i, column := range columns {
		if table.Col(column) != i {
			t.Errorf("column %q", column)
		}
	}
	if table.Col("missing") != -1 {
		t.Fatal("missing column found")
	}
	for _, content := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comments only\n"} {
		path := filepath.Join(t.TempDir(), "bad.tsv")
		if err := os.WriteFile(path, []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", content)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing.tsv")); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25"} {
		value, ok, err := fixture.Float(field)
		if err != nil || ok != (field != "-") {
			t.Fatalf("Float(%q): %v, %v", field, ok, err)
		}
		if field == "nan" && !math.IsNaN(value) || field == "inf" && !math.IsInf(value, 1) || field == "-inf" && !math.IsInf(value, -1) || field == "1.25" && value != 1.25 {
			t.Errorf("Float(%q) = %v", field, value)
		}
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("accepted invalid float")
	}
	values, err := fixture.Floats("1.25;2.5", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, 2.5}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	values, err = fixture.Floats("-", ";")
	if err != nil || len(values) != 0 {
		t.Fatalf("absent list: %v, %v", values, err)
	}
	if _, err := fixture.Floats("1;bad", ";"); err == nil {
		t.Fatal("accepted invalid list")
	}
	if _, err := fixture.Floats("1;-", ";"); err == nil {
		t.Fatal("accepted absent list member")
	}
}
