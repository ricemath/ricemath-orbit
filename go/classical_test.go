package orbit

import (
	"testing"

	"github.com/ricemath/ricemath-orbit-rust/go/internal/fixture"
)

func classicalEval[T Float](n, f string, a []T) (T, error) {
	c := Classical[T]{a[0], a[1], a[2], a[3], a[4], a[5]}
	var err error
	fields := []string{"p", "e", "i", "raan", "argp", "nu"}
	var out []T
	switch n {
	case "classical_to_state":
		var v State[T]
		v, err = ClassicalToState(c, a[6])
		fields, out = []string{"r_x", "r_y", "r_z", "v_x", "v_y", "v_z"}, []T{v.R[0], v.R[1], v.R[2], v.V[0], v.V[1], v.V[2]}
	case "classical_to_delaunay":
		var d Delaunay[T]
		d, err = ClassicalToDelaunay(c, a[6])
		fields, out = []string{"big_l", "big_g", "big_h", "l", "g", "h"}, []T{d.BigL, d.BigG, d.BigH, d.L, d.G, d.H}
	case "state_to_classical":
		c, err = StateToClassical(State[T]{[3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}}, a[6])
	case "delaunay_to_classical":
		c, err = DelaunayToClassical(Delaunay[T]{a[0], a[1], a[2], a[3], a[4], a[5]}, a[6])
	default:
		return 0, noValue("unknown function")
	}
	if out == nil {
		out = []T{c.P, c.E, c.I, c.Raan, c.Argp, c.Nu}
	}
	for i, name := range fields {
		if name == f {
			return out[i], err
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
