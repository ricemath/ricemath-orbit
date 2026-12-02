package orbit

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-orbit-rust/go/internal/fixture"
)

func classicalEval[T Float](n, f string, a []T) (T, error) {
	c := Classical[T]{a[0], a[1], a[2], a[3], a[4], a[5]}
	switch n {
	case "classical_to_state":
		s, e := ClassicalToState(c, a[6])
		if e != nil {
			return 0, e
		}
		return pickOrbitField(f, []string{"r_x", "r_y", "r_z", "v_x", "v_y", "v_z"}, []T{s.R[0], s.R[1], s.R[2], s.V[0], s.V[1], s.V[2]})
	case "state_to_classical":
		s := State[T]{[3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}}
		v, e := StateToClassical(s, a[6])
		if e != nil {
			return 0, e
		}
		c = v
	case "classical_to_delaunay":
		d, e := ClassicalToDelaunay(c, a[6])
		if e != nil {
			return 0, e
		}
		return pickOrbitField(f, []string{"big_l", "big_g", "big_h", "l", "g", "h"}, []T{d.BigL, d.BigG, d.BigH, d.L, d.G, d.H})
	case "delaunay_to_classical":
		v, e := DelaunayToClassical(Delaunay[T]{a[0], a[1], a[2], a[3], a[4], a[5]}, a[6])
		if e != nil {
			return 0, e
		}
		c = v
	default:
		return 0, noValue("unknown function")
	}
	return pickOrbitField(f, []string{"p", "e", "i", "raan", "argp", "nu"}, []T{c.P, c.E, c.I, c.Raan, c.Argp, c.Nu})
}

func pickOrbitField[T Float](f string, names []string, values []T) (T, error) {
	for i, n := range names {
		if n == f {
			return values[i], nil
		}
	}
	return 0, noValue("unknown field")
}

func conicEval[T Float](n string, a []T) (T, error) {
	switch n {
	case "flight_path_angle":
		return FlightPathAngle(a[0], a[1])
	case "radius_at_true":
		return RadiusAtTrue(a[0], a[1], a[2])
	case "speed_at_true":
		return SpeedAtTrue(a[0], a[1], a[2], a[3])
	case "true_at_radius":
		return TrueAtRadius(a[0], a[1], a[2])
	}
	return 0, noValue("unknown function")
}

func classicalReplay[T Float](t *testing.T) {
	t.Helper()
	counts := make([][2]int, 0, 2)
	for _, n := range []string{"classical_to_state", "state_to_classical"} {
		r := replay(t, n, func(_, f string, a []T) (T, error) { return classicalEval(n, f, a) })
		counts = append(counts, [2]int{r.rows, r.errorRows})
	}
	want := [][2]int{{102, 24}, {144, 24}}
	if is32[T]() {
		want = [][2]int{{97, 25}, {138, 24}}
	}
	checkCounts(t, counts, want)
	orbitSupplement[T](t, "delaunay", 7, 485, classicalEval[T])
	orbitSupplement[T](t, "conic_point", 4, 137, func(n, _ string, a []T) (T, error) { return conicEval(n, a) })
}

func orbitSupplement[T Float](t *testing.T, name string, nargs, want int, eval func(string, string, []T) (T, error)) {
	t.Helper()
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	table, e := fixture.Read("../tests/data/" + name + suffix + ".tsv")
	if e != nil {
		t.Fatal(e)
	}
	c := replayColumns{errorCol: nargs + 2, o: nargs + 3, scale: nargs + 4, k: nargs + 5, x: nargs + 6}
	rep := replayReport{}
	for _, row := range table.Rows {
		a := make([]T, nargs)
		for i := range a {
			v, e := replayNum(row[i+2])
			if e != nil {
				t.Fatal(e)
			}
			a[i] = T(v)
		}
		y, e := eval(row[0], row[1], a)
		if e == nil && row[0] == "classical_to_delaunay" && row[1] == "big_l" {
			delaunayProperties(t, a)
		}
		rep.rows++
		if row[c.errorCol] != "-" && row[c.errorCol] != "NoValue" {
			row[c.errorCol] = "InvalidInput:" + row[c.errorCol]
		}
		failures, pe := replayCheckRow(c, row, y, e, &rep)
		if pe != nil {
			t.Fatal(pe)
		}
		for _, f := range failures {
			t.Errorf("%s %v: %s", name, row, f)
		}
	}
	t.Logf("%s %T: %+v", name, *new(T), rep)
	if rep.rows != want {
		t.Fatalf("rows %d want %d", rep.rows, want)
	}
}

func TestClassicalToStateAndDelaunayReplay(t *testing.T) {
	classicalReplay[float64](t)
	classicalReplay[float32](t)
}

func classicalCases[T Float]() []Classical[T] {
	out := make([]Classical[T], 0, 8)
	for _, v := range [][5]T{{5, 2, 3, 4, 5}, {15, 4, 8, 9, 11}, {35, 8, 13, 14, 17}, {55, 13, 19, 23, 24}, {75, 21, 27, 31, 29}, {95, 29, 41, 47, 35}, {150, 7, 53, 58, 8}, {300, 25, 61, 3, 9}} {
		out = append(out, Classical[T]{7, v[0] / 100, v[1] / 10, v[2] / 10, v[3] / 10, v[4] / 10})
	}
	return out
}

func classicalRoundTrips[T Float](t *testing.T) {
	t.Helper()
	for _, c := range classicalCases[T]() {
		s, err := ClassicalToState(c, 3)
		if err != nil {
			t.Fatal(err)
		}
		back, err := StateToClassical(s, 3)
		if err != nil {
			t.Fatal(err)
		}
		r, err := ClassicalToState(back, 3)
		if err != nil {
			t.Fatal(err)
		}
		if Norm(Sub(s.R, r.R)) > 512*epsilon[T]()*Norm(s.R) || Norm(Sub(s.V, r.V)) > 512*epsilon[T]()*Norm(s.V) {
			t.Fatal(c, back)
		}
		if back.I < 0 || back.I > T(math.Pi) || back.Raan < 0 || back.Raan >= T(2*math.Pi) || back.Argp < 0 || back.Argp >= T(2*math.Pi) || back.Nu <= -T(math.Pi) || back.Nu > T(math.Pi) {
			t.Fatal(back)
		}
		actual := Dot(s.V, s.V)/2 - 3/Norm(s.R)
		for _, v := range []Classical[T]{c, back} {
			expected := -3 * (1 - v.E*v.E) / (2 * v.P)
			if abs(actual-expected) > 512*epsilon[T]()*abs(expected) {
				t.Fatal(actual, expected)
			}
		}
	}
}

func TestClassicalToStateRoundTripsAndEnergy(t *testing.T) {
	classicalRoundTrips[float64](t)
	classicalRoundTrips[float32](t)
}

func TestClassicalToStateF32Agrees(t *testing.T) {
	for i, c := range classicalCases[float64]() {
		s, e := ClassicalToState(c, 3)
		a, f := ClassicalToState(classicalCases[float32]()[i], 3)
		b := [3]float64{float64(a.R[0]), float64(a.R[1]), float64(a.R[2])}
		v := [3]float64{float64(a.V[0]), float64(a.V[1]), float64(a.V[2])}
		if e != nil || f != nil || Norm(Sub(s.R, b)) > 1e-4*Norm(s.R) || Norm(Sub(s.V, v)) > 1e-4*Norm(s.V) {
			t.Fatal(c, e, f)
		}
	}
}

func TestClassicalToStateCircularAndRadial(t *testing.T) {
	for _, vy := range []float64{1, -1} {
		s := State[float64]{[3]float64{1, 0, 0}, [3]float64{0, vy, 0}}
		c, e := StateToClassical(s, 1)
		inc := 0.
		if vy < 0 {
			inc = math.Pi
		}
		if e != nil || c.E > 1e-15 || math.Abs(c.I-inc) > 1e-15 || math.Float64bits(c.Raan) != 0 || math.Float64bits(c.Argp) != 0 || math.Abs(c.Nu) > 1e-15 {
			t.Fatal(c, e)
		}
	}
	_, err := ClassicalToState(Classical[float64]{1, 2, .5, 0, 0, 3}, 1)
	if !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	_, err = StateToClassical(State[float64]{[3]float64{1, 2, 3}, [3]float64{2, 4, 6}}, 1)
	if !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

func delaunayDomains[T Float](t *testing.T) {
	t.Helper()
	for _, v := range []struct {
		n, f  string
		a     []T
		names []string
	}{{"classical_to_delaunay", "big_l", []T{1, 0, 0, 0, 0, 0, 1}, []string{"p", "e", "i", "raan", "argp", "nu", "mu"}}, {"delaunay_to_classical", "p", []T{1, 1, 1, 0, 0, 0, 1}, []string{"big_l", "big_g", "big_h", "l", "g", "h", "mu"}}} {
		for i, name := range v.names {
			for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
				a := append([]T(nil), v.a...)
				a[i] = bad
				_, err := classicalEval(v.n, v.f, a)
				var in *InvalidInputError
				if !errors.As(err, &in) || in.Name != name {
					t.Fatal(name, err)
				}
			}
		}
	}
	for _, v := range []struct {
		n       string
		a       []T
		indices []int
		bad     []T
	}{{"classical_to_delaunay", []T{1, 0, 0, 0, 0, 0, 1}, []int{0, 0, 1, 1, 2, 2, 6}, []T{0, -1, -1, 1, -1, 4, 0}}, {"delaunay_to_classical", []T{1, 1, 1, 0, 0, 0, 1}, []int{0, 1, 1, 1, 2, 6}, []T{0, 0, -1, 2, 2, 0}}} {
		for j, i := range v.indices {
			a := append([]T(nil), v.a...)
			a[i] = v.bad[j]
			_, err := classicalEval(v.n, "p", a)
			if !errors.Is(err, ErrInvalidInput) {
				t.Fatal(a, err)
			}
		}
	}
	d, err := ClassicalToDelaunay(Classical[T]{P: 1}, 1)
	if err != nil || d.BigL != 1 || d.BigG != 1 || d.BigH != 1 {
		t.Fatal(d, err)
	}
	c, err := DelaunayToClassical(d, 1)
	if err != nil || c.E != 0 {
		t.Fatal(c, err)
	}
	d.BigH = -1
	c, err = DelaunayToClassical(d, 1)
	if err != nil || abs(c.I-T(math.Pi)) > epsilon[T]() {
		t.Fatal(c, err)
	}
}
func TestDelaunayDomains(t *testing.T) { delaunayDomains[float64](t); delaunayDomains[float32](t) }
func conicProperties[T Float](t *testing.T) {
	t.Helper()
	for _, e := range []T{.0001, .5, 1, 2, 5} {
		for _, nu := range []T{-1, -.5, .5, 1} {
			r, err := RadiusAtTrue(3, e, nu)
			if err != nil {
				t.Fatal(err)
			}
			back, err := TrueAtRadius(3, e, r)
			bound := 32 * epsilon[T]() * (abs(nu) + (2+e)/(e*abs(sin(nu))))
			if err != nil || abs(back-abs(nu)) > bound {
				t.Fatal(e, nu, back, err)
			}
			angle, err := FlightPathAngle(e, nu)
			opposite, oe := FlightPathAngle(e, -nu)
			if err != nil || oe != nil || abs(angle+opposite) > 32*epsilon[T]() {
				t.Fatal(angle, opposite, err, oe)
			}
			s, err := ClassicalToState(Classical[T]{3, e, T(1) / 3, .5, 1, nu}, 7)
			if err != nil {
				t.Fatal(err)
			}
			speed, se := SpeedAtTrue(3, e, nu, 7)
			want := atan2(Dot(s.R, s.V), Norm(Cross(s.R, s.V)))
			if se != nil || abs(speed-Norm(s.V)) > 128*epsilon[T]()*speed || abs(r-Norm(s.R)) > 128*epsilon[T]()*r || abs(angle-want) > 128*epsilon[T]() {
				t.Fatal(s, speed, angle, se)
			}
		}
	}
	for _, nu := range []T{-T(math.Pi), -1, 0, T(math.Pi), 100} {
		a, err := FlightPathAngle(T(0), nu)
		if err != nil || a != 0 {
			t.Fatal(a, err)
		}
	}
	for _, v := range []struct{ p, e, r, want T }{{2, 1, 1, 0}, {3, .5, 6, T(math.Pi)}} {
		a, err := TrueAtRadius(v.p, v.e, v.r)
		if err != nil || abs(a-v.want) > 2*epsilon[T]() {
			t.Fatal(a, err)
		}
	}
}

func TestFlightPathAngleProperties(t *testing.T) {
	conicProperties[float64](t)
	conicProperties[float32](t)
}

func delaunayProperties[T Float](t *testing.T, a []T) {
	t.Helper()
	c := Classical[T]{a[0], a[1], a[2], a[3], a[4], a[5]}
	mu := a[6]
	d, err := ClassicalToDelaunay(c, mu)
	if err != nil {
		t.Fatal(err)
	}
	back, err := DelaunayToClassical(d, mu)
	if err != nil {
		t.Fatal(err)
	}
	axis := c.P / ((1 - c.E) * (1 + c.E))
	for _, v := range [][3]T{{d.BigH / d.BigG, cos(c.I), 1}, {d.BigL * d.BigL / mu, axis, abs(axis)}, {back.P, c.P, c.P}, {back.E, c.E, 1 / fmax(c.E, sqrt(epsilon[T]()))}, {back.I, c.I, 1 / fmax(abs(sin(c.I)), sqrt(epsilon[T]()))}, {back.Raan, c.Raan, 1}, {back.Argp, c.Argp, 2}, {back.Nu, c.Nu, (1 + abs(c.Nu)) / (1 - c.E)}} {
		if abs(v[0]-v[1]) > 64*epsilon[T]()*v[2] {
			t.Fatal(c, v)
		}
	}
}
