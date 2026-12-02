package orbit

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-orbit-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "version = \""+Version+"\"") {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-orbit-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration")
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err      error
		sentinel error
		text     string
	}{
		{&InvalidInputError{Name: "e", Reason: "outside domain"}, ErrInvalidInput, "invalid input e: outside domain"},
		{&NoValueError{Reason: "overflow"}, ErrNoValue, "no value: overflow"},
		{&NoConvergenceError{Reason: "iteration limit"}, ErrNoConvergence, "no convergence: iteration limit"},
	}
	for i, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			if tc.err.Error() != tc.text {
				t.Fatal(tc.err)
			}
			wrapped := fmt.Errorf("wrapped: %w", tc.err)
			for j, sentinel := range []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence} {
				if errors.Is(wrapped, sentinel) != (i == j) {
					t.Fatalf("wrong match for %v", sentinel)
				}
			}
			var input *InvalidInputError
			var value *NoValueError
			var convergence *NoConvergenceError
			switch i {
			case 0:
				if !errors.As(wrapped, &input) || input.Name != "e" || input.Reason != "outside domain" {
					t.Fatal("lost input fields")
				}
			case 1:
				if !errors.As(wrapped, &value) || value.Reason != "overflow" {
					t.Fatal("lost value fields")
				}
			case 2:
				if !errors.As(wrapped, &convergence) || convergence.Reason != "iteration limit" {
					t.Fatal("lost convergence fields")
				}
			}
		})
	}
}

func TestFixtureTables(t *testing.T) {
	for name, count := range map[string]int{"values.tsv": 2791, "values_f32.tsv": 2776} {
		t.Run(name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + name)
			if err != nil {
				t.Fatal(err)
			}
			columns := strings.Fields("function variant a1 a2 a3 a4 a5 a6 a7 a8 error o scale k x")
			if len(table.Rows) != count || !slices.Equal(table.Columns, columns) {
				t.Fatal("fixture shape changed")
			}
			for i, column := range columns {
				if table.Col(column) != i {
					t.Fatal(column)
				}
			}
			if table.Col("missing") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

func TestFixtureReadFailures(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, content := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# no header\n"} {
		if err := os.WriteFile(path, []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("accepted malformed table")
		}
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"nan", "inf", "-inf", "1.25", "-", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "bad":
			if err == nil {
				t.Fatal("accepted bad number")
			}
		case "-":
			if ok || err != nil {
				t.Fatal("missing value")
			}
		default:
			if !ok || err != nil {
				t.Fatal(field, err)
			}
			if (field == "nan" && !math.IsNaN(v)) || (field == "inf" && !math.IsInf(v, 1)) || (field == "-inf" && !math.IsInf(v, -1)) || (field == "1.25" && v != 1.25) {
				t.Fatal(field, v)
			}
		}
	}
}

func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1.25,-2", ",")
	if err != nil || !slices.Equal(values, []float64{1.25, -2}) {
		t.Fatal(values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal(values, err)
	}
	for _, field := range []string{"bad", "1,-"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatal("accepted bad list")
		}
	}
}
