package orbit

import (
	"errors"
	"math"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"
)

var (
	stateFields = []string{"r_x", "r_y", "r_z", "v_x", "v_y", "v_z"}
	eqFields    = []string{"p", "f", "g", "h", "k", "l"}
	clFields    = []string{"p", "e", "i", "raan", "argp", "nu"}
)

func eqOf[T Float](a []T) Equinoctial[T] { return Equinoctial[T]{a[0], a[1], a[2], a[3], a[4], a[5]} }
func eqVals[T Float](q Equinoctial[T]) []T { return []T{q.P, q.F, q.G, q.H, q.K, q.L} }
func stateVals[T Float](s State[T]) []T    { return append(s.R[:], s.V[:]...) }

func equinoctialEval[T Float](name, field string, a []T) (T, error) {
	var vals []T
	var fields []string
	var err error
	switch name {
	case "equinoctial_to_state":
		var s State[T]
		s, err = EquinoctialToState(eqOf(a), a[6])
		vals, fields = stateVals(s), stateFields
	case "state_to_equinoctial":
		var q Equinoctial[T]
		q, err = StateToEquinoctial(State[T]{[3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}}, a[6])
		vals, fields = eqVals(q), eqFields
	case "classical_to_equinoctial":
		var q Equinoctial[T]
		q, err = ClassicalToEquinoctial(Classical[T]{a[0], a[1], a[2], a[3], a[4], a[5]})
		vals, fields = eqVals(q), eqFields
	default:
		var c Classical[T]
		c, err = EquinoctialToClassical(eqOf(a))
		vals, fields = []T{c.P, c.E, c.I, c.Raan, c.Argp, c.Nu}, clFields
	}
	if i := slices.Index(fields, field); err == nil && i >= 0 {
		return vals[i], nil
	} else if err == nil {
		return 0, noValue("unknown field " + field)
	}
	return 0, err
}

// TestEquinoctialToStateReplay replays EquinoctialToState, StateToEquinoctial,
// ClassicalToEquinoctial and EquinoctialToClassical over both fixture files.
func TestEquinoctialToStateReplay(t *testing.T) {
	names := []string{"equinoctial_to_state", "state_to_equinoctial", "classical_to_equinoctial", "equinoctial_to_classical"}
	want64 := [][2]int{{96, 24}, {138, 24}, {103, 19}, {97, 19}}
	want32 := [][2]int{{96, 24}, {138, 24}, {98, 20}, {97, 19}}
	for i, n := range names {
		f := func(_, field string, a []float64) (float64, error) { return equinoctialEval(n, field, a) }
		g := func(_, field string, a []float32) (float32, error) { return equinoctialEval(n, field, a) }
		r64, r32 := replay(t, n, f), replay(t, n, g)
		if got := [2]int{r64.rows, r64.errorRows}; got != want64[i] {
			t.Errorf("%s float64 counts %v want %v", n, got, want64[i])
		}
		if got := [2]int{r32.rows, r32.errorRows}; got != want32[i] {
			t.Errorf("%s float32 counts %v want %v", n, got, want32[i])
		}
	}
}

var longitudeNames = []string{"mean_longitude_from_true", "eccentric_longitude_from_mean", "true_longitude_from_mean"}

func longitudeEval[T Float](name string, f, g, angle T) (T, error) {
	return []func(T, T, T) (T, error){MeanLongitudeFromTrue[T], EccentricLongitudeFromMean[T], TrueLongitudeFromMean[T]}[slices.Index(longitudeNames, name)](f, g, angle)
}

func wrap64(x float64) float64 { return math.Atan2(math.Sin(x), math.Cos(x)) }

func longitudeReplay[T Float](t *testing.T, file string, bits int) {
	text, err := os.ReadFile("../tests/data/" + file)
	if err != nil {
		t.Fatal(err)
	}
	var counts, errs [3]int
	num := func(s string, b int) float64 {
		v, e := strconv.ParseFloat(s, b)
		if e != nil {
			t.Fatalf("%s: %v", file, e)
		}
		return v
	}
	for _, line := range strings.Split(string(text), "\n") {
		c := strings.Fields(line)
		if len(c) == 0 || strings.HasPrefix(line, "#") {
			continue
		}
		if len(c) != 9 {
			t.Fatalf("malformed row: %s", line)
		}
		idx := slices.Index(longitudeNames, c[0])
		got, err := longitudeEval(c[0], T(num(c[1], bits)), T(num(c[2], bits)), T(num(c[3], bits)))
		var in *InvalidInputError
		if c[4] != "-" {
			errs[idx]++
			if !errors.As(err, &in) || in.Name != c[4] {
				t.Errorf("%s: %v", line, err)
			}
			continue
		}
		counts[idx]++
		y, want := float64(got), num(c[5], 64)
		bound := num(c[7], 64) * float64(epsilon[T]()) * num(c[6], 64)
		if err != nil || y < 0 || y >= 2*math.Pi+1e-6 || math.Abs(wrap64(y-want)) > bound || math.Abs(wrap64(num(c[8], 64)-want)) > bound {
			t.Errorf("%s: got %v, %v, bound %g", line, y, err, bound)
		}
	}
	t.Logf("%s: rows %v, error rows %v", file, counts, errs)
	if counts != [3]int{32, 32, 32} || errs != [3]int{13, 13, 13} {
		t.Errorf("%s: counts %v errors %v", file, counts, errs)
	}
}

// TestMeanLongitudeFromTrueReplay replays the three longitude functions.
func TestMeanLongitudeFromTrueReplay(t *testing.T) {
	longitudeReplay[float64](t, "equinoctial_longitude.tsv", 64)
	longitudeReplay[float32](t, "equinoctial_longitude_f32.tsv", 32)
}

func TestEquinoctialToStateCircularEquatorialAndDomainRules(t *testing.T) {
	s := State[float64]{[3]float64{1, 0, 0}, [3]float64{0, 1, 0}}
	q, err := StateToEquinoctial(s, 1)
	if err != nil {
		t.Fatal(err)
	}
	for _, x := range eqVals(q)[1:] {
		if math.Abs(x) > 1e-15 {
			t.Errorf("circular equatorial element %v", x)
		}
	}
	var nv *NoValueError
	if _, err := StateToEquinoctial(State[float64]{s.R, [3]float64{0, -1, 0}}, 1); !errors.As(err, &nv) {
		t.Errorf("retrograde equatorial: %v", err)
	}
	var in *InvalidInputError
	q.P = -1
	_, err = EquinoctialToState(q, 1)
	if !errors.As(err, &in) || in.Name != "p" || !errors.Is(err, ErrInvalidInput) {
		t.Errorf("negative p: %v", err)
	}
}

func longitudeChecks[T Float](t *testing.T) {
	nan := T(math.NaN())
	for _, name := range longitudeNames {
		for _, c := range []struct {
			args [3]T
			want string
		}{{[3]T{nan, nan, nan}, "f"}, {[3]T{1, nan, nan}, "g"}, {[3]T{1, 0, nan}, "e"}} {
			_, err := longitudeEval(name, c.args[0], c.args[1], c.args[2])
			var in *InvalidInputError
			if !errors.As(err, &in) || in.Name != c.want {
				t.Errorf("%s %v: want name %s, got %v", name, c.args, c.want, err)
			}
		}
	}
}

func TestMeanLongitudeFromTrueInverseEquationAndInputOrder(t *testing.T) {
	longitudeChecks[float64](t)
	longitudeChecks[float32](t)
}
