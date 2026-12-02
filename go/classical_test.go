package orbit

import (
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-orbit-rust/go/internal/fixture"
)

func classicalEval[T Float](n, f string, a []T) (T, error) {
	c := Classical[T]{a[0], a[1], a[2], a[3], a[4], a[5]}
	var out any
	var err error
	switch n {
	case "classical_to_state":
		out, err = ClassicalToState(c, a[6])
	case "state_to_classical":
		out, err = StateToClassical(State[T]{[3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}}, a[6])
	case "classical_to_delaunay":
		out, err = ClassicalToDelaunay(c, a[6])
	case "delaunay_to_classical":
		out, err = DelaunayToClassical(Delaunay[T]{a[0], a[1], a[2], a[3], a[4], a[5]}, a[6])
	default:
		return 0, noValue("unknown function")
	}
	if err != nil {
		return 0, err
	}
	// Fixture field names differ from exported names only by case and underscores.
	v := reflect.ValueOf(out)
	path := strings.Split(f, "_")
	if len(path) == 2 && (path[0] == "r" || path[0] == "v") {
		return T(v.FieldByName(strings.ToUpper(path[0])).Index(strings.Index("xyz", path[1])).Float()), nil
	}
	for i := 0; i < v.NumField(); i++ {
		if strings.EqualFold(v.Type().Field(i).Name, strings.ReplaceAll(f, "_", "")) {
			return T(v.Field(i).Float()), nil
		}
	}
	return 0, noValue("unknown field")
}

func conicEval[T Float](n, _ string, a []T) (T, error) {
	return map[string]func() (T, error){
		"flight_path_angle": func() (T, error) { return FlightPathAngle(a[0], a[1]) },
		"radius_at_true":    func() (T, error) { return RadiusAtTrue(a[0], a[1], a[2]) },
		"speed_at_true":     func() (T, error) { return SpeedAtTrue(a[0], a[1], a[2], a[3]) },
		"true_at_radius":    func() (T, error) { return TrueAtRadius(a[0], a[1], a[2]) },
	}[n]()
}

func classicalReplay[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []string{"classical_to_state", "state_to_classical"} {
		replay(t, n, func(_, f string, a []T) (T, error) { return classicalEval(n, f, a) })
	}
	orbitSupplement[T](t, "delaunay", 7, 485, classicalEval[T])
	orbitSupplement[T](t, "conic_point", 4, 137, conicEval[T])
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
		values, e := fixture.Floats(strings.Join(row[2:2+nargs], ","), ",")
		if e != nil {
			t.Fatal(e)
		}
		a := make([]T, len(values))
		for i, v := range values {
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
