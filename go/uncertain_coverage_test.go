package orbit

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
	"testing"
)

const uncertainHeaderPath = "../capi/include/ricemath_orbit_uncertain.h"

// cannotHaveUncertainForm lists the functions of the C header that cannot have an
// uncertainty form in Go, each with its reason. It is empty: every C function has one.
var cannotHaveUncertainForm = map[string]string{}

var (
	headerForm = regexp.MustCompile(`\brm_orbit_([a-z0-9_]+?)_(u|propagate)\(`)
	goForm     = regexp.MustCompile(`(?m)^func (?:New)?([A-Z][A-Za-z0-9]*?)(U|Propagate)\[`)
)

func camel(name string) string {
	var b strings.Builder
	for _, part := range strings.Split(name, "_") {
		b.WriteString(strings.ToUpper(part[:1]) + part[1:])
	}
	return b.String()
}

// headerFunctions returns the base names (f64 form; the _f32 form counts with it) that
// have a _u or a _propagate form in the header text, with the forms found.
func headerFunctions(header string) map[string]map[string]bool {
	out := map[string]map[string]bool{}
	for _, m := range headerForm.FindAllStringSubmatch(header, -1) {
		name := strings.TrimSuffix(m[1], "_f32")
		if out[name] == nil {
			out[name] = map[string]bool{}
		}
		out[name][m[2]] = true
	}
	return out
}

// missingForms returns "name:form" for each form of the header that go source lacks.
func missingForms(header, goSource string, exempt map[string]string) []string {
	have := map[string]bool{}
	for _, m := range goForm.FindAllStringSubmatch(goSource, -1) {
		have[m[1]+m[2]] = true
	}
	var missing []string
	for name := range headerFunctions(header) {
		if _, ok := exempt[name]; ok {
			continue
		}
		for _, form := range []string{"U", "Propagate"} {
			if !have[camel(name)+form] {
				missing = append(missing, name+":"+form)
			}
		}
	}
	sort.Strings(missing)
	return missing
}

func readGoSource(t *testing.T) string {
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	var b strings.Builder
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		b.WriteString(readGoFolderFile(t, f))
		b.WriteString("\n")
	}
	return b.String()
}

// Scenario: Each function with an uncertainty form in the C header has one in go/, or is in the reasoned list.
func TestUncertainFormCoverage(t *testing.T) {
	raw, err := os.ReadFile(uncertainHeaderPath)
	if err != nil {
		t.Fatal(err)
	}
	header, src := string(raw), readGoSource(t)
	if n := len(headerFunctions(header)); n < 40 {
		t.Fatalf("only %d functions found in the header", n)
	}
	if missing := missingForms(header, src, cannotHaveUncertainForm); len(missing) > 0 {
		t.Fatalf("no Go uncertainty form for: %v", missing)
	}
	for name, reason := range cannotHaveUncertainForm {
		if strings.TrimSpace(reason) == "" || strings.Contains(strings.ToLower(reason), "not written") {
			t.Fatalf("%s: the reason is empty or is 'not written yet'", name)
		}
		if _, ok := headerFunctions(header)[name]; !ok {
			t.Fatalf("%s is in the list but not in the header", name)
		}
	}
}

// Scenario: The coverage test fails when one form is removed.
func TestUncertainFormCoverageDetectsRemoval(t *testing.T) {
	raw, err := os.ReadFile(uncertainHeaderPath)
	if err != nil {
		t.Fatal(err)
	}
	src := readGoSource(t)
	for _, form := range []string{"func TrueAtRadiusU[", "func PropagateJ2SecularPropagate[", "func NewHohmannU["} {
		if !strings.Contains(src, form) {
			t.Fatalf("source lacks %s", form)
		}
		cut := strings.Replace(src, form, "func removed[", 1)
		if len(missingForms(string(raw), cut, nil)) != 1 {
			t.Fatalf("removing %s was not detected: %v", form, missingForms(string(raw), cut, nil))
		}
	}
	// A function in the reasoned list is not reported.
	cut := strings.Replace(src, "func TrueAtRadiusU[", "func removed[", 1)
	if got := missingForms(string(raw), cut, map[string]string{"true_at_radius": "test reason"}); len(got) != 0 {
		t.Fatalf("exempt function reported: %v", got)
	}
}

// Scenario: propagate_j2_secular gradient against central differences, correlated, wrap seam and near-limit cases.
func TestPropagateJ2SecularUncertain(t *testing.T) {
	v := []float64{1.2e7, 0.1, 0.9, 0.5, 0.3, 0.4, 3600, 3.986e14, 1.08e-3, 6.378e6}
	s := []float64{1000, 0.001, 0.001, 0.001, 0.001, 0.001, 1, 0, 0, 0}
	flat := func(x []float64) [6]float64 {
		c, err := PropagateJ2Secular(Classical[float64]{P: x[0], E: x[1], I: x[2], Raan: x[3], Argp: x[4], Nu: x[5]}, x[6], x[7], x[8], x[9])
		if err != nil {
			t.Fatal(err)
		}
		return [6]float64{c.P, c.E, c.I, c.Raan, c.Argp, c.Nu}
	}
	corr := make([][]float64, 10)
	for i := range corr {
		corr[i] = make([]float64, 10)
		corr[i][i] = 1
	}
	corr[0][1], corr[1][0] = 0.8, 0.8
	got, err := PropagateJ2SecularPropagate(v, s, corr)
	if err != nil {
		t.Fatal(err)
	}
	plain := flat(v)
	for k, o := range []Propagated[float64]{got.P, got.E, got.I, got.Raan, got.Argp, got.Nu} {
		if o.Output.Err != nil || math.Float64bits(o.Output.Value) != math.Float64bits(plain[k]) {
			t.Fatalf("output %d: %v", k, o.Output)
		}
		for j := range v {
			h := 1e-6 * math.Max(math.Abs(v[j]), 1e-3)
			a, b := append([]float64(nil), v...), append([]float64(nil), v...)
			a[j] += h
			b[j] -= h
			fd := (flat(a)[k] - flat(b)[k]) / (2 * h)
			if math.Abs(fd-o.Gradient[j]) > 1e-5*(math.Abs(fd)+math.Abs(o.Gradient[j])+1e-9) {
				t.Fatalf("output %d input %d: gradient %v finite difference %v", k, j, o.Gradient[j], fd)
			}
		}
	}
	ind, eind := PropagateJ2SecularPropagate(v, s, nil)
	if eind != nil {
		t.Fatal(eind)
	}
	if ind.Raan.Output.StdDev == got.Raan.Output.StdDev {
		t.Fatal("correlation had no effect")
	}
}

// Scenario: propagate_j2_secular wrap seam and near-limit cases.
func TestPropagateJ2SecularSeam(t *testing.T) {
	// Seam: the nominal raan is within 2 std of the wrap at 0.
	m := func(x, sd float64) Measured[float64] { return Measured[float64]{x, sd} }
	seam, err := PropagateJ2SecularU(m(1.2e7, 0), m(0.1, 0), m(0.9, 0), m(0.0001, 0.01), m(0.3, 0), m(0.4, 0), m(0, 0), m(3.986e14, 0), m(1.08e-3, 0), m(6.378e6, 0))
	if err != nil || seam.Raan.Err == nil {
		t.Fatalf("seam %v %v", seam.Raan, err)
	}
	var unavailable *UnavailableError
	if !errors.As(seam.Raan.Err, &unavailable) {
		t.Fatalf("seam error %v", seam.Raan.Err)
	}
	if seam.P.Err != nil {
		t.Fatal("p must stay available")
	}
	// Near-limit: e within 2 std of 1.
	near, err := PropagateJ2SecularU(m(1.2e7, 0), m(0.99, 0.01), m(0.9, 0), m(0.5, 0), m(0.3, 0), m(0.4, 0), m(3600, 0), m(3.986e14, 0), m(1.08e-3, 0), m(6.378e6, 0))
	if err != nil || near.P.Warning == nil || near.P.Warning.Kind != WarningNearLimit {
		t.Fatalf("near-limit %v %v", near.P, err)
	}
}
