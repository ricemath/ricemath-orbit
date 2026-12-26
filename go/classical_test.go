package orbit

import (
	"math"
	"reflect"
	"strings"
	"testing"

	"ricemath.com/orbit/internal/fixture"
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
	field := v.FieldByNameFunc(func(name string) bool { return strings.EqualFold(name, strings.ReplaceAll(f, "_", "")) })
	if v.Field(0).Kind() == reflect.Array {
		field = v.FieldByName(strings.ToUpper(f[:1])).Index(strings.Index("xyz", f[2:]))
	}
	return T(field.Float()), nil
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
	for _, n := range []string{"classical_to_state", "state_to_classical"} {
		replay(t, n, func(_, f string, a []T) (T, error) { return classicalEval(n, f, a) })
	}
	orbitSupplement[T](t, "delaunay", 7, 485, classicalEval[T])
	orbitSupplement[T](t, "conic_point", 4, 137, conicEval[T])
}

func orbitSupplement[T Float](t *testing.T, name string, nargs, want int, eval func(string, string, []T) (T, error)) {
	suffix := map[bool]string{true: "_f32"}[is32[T]()]
	table, e := fixture.Read(repoPath(t, "tests/data/"+name+suffix+".tsv"))
	if e != nil {
		t.Fatal(e)
	}
	c := replayColumns{errorCol: nargs + 2, o: nargs + 3, scale: nargs + 4, k: nargs + 5, x: nargs + 6}
	rep := replayReport{rows: len(table.Rows)}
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
		if row[c.errorCol] != "-" && row[c.errorCol] != "NoValue" {
			row[c.errorCol] = "InvalidInput:" + row[c.errorCol]
		}
		failures, pe := replayCheckRow(&c, row, y, e, &rep)
		if pe != nil || len(failures) > 0 {
			t.Fatalf("%s %v: %v %v", name, row, failures, pe)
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

func retrogradeInclinationCheck[T Float](t *testing.T) {
	d := Delaunay[T]{BigL: 1, BigG: 1, BigH: -1, L: 0.5, G: 1, H: 2}
	c, err := DelaunayToClassical(d, 1)
	if err != nil || float64(c.I) > math.Pi {
		t.Fatalf("delaunay i=%v err=%v", c.I, err)
	}
	if _, rtErr := ClassicalToState(c, 1); rtErr != nil {
		t.Fatalf("round trip: %v", rtErr)
	}
	c2, err := StateToClassical(State[T]{R: [3]T{1, 0, 0}, V: [3]T{0, -1, 0}}, 1)
	if err != nil || float64(c2.I) > math.Pi {
		t.Fatalf("state i=%v err=%v", c2.I, err)
	}
	if _, err := ClassicalToState(c2, 1); err != nil {
		t.Fatalf("round trip: %v", err)
	}
}

func TestRetrogradeInclinationStaysInRange(t *testing.T) {
	retrogradeInclinationCheck[float32](t)
	retrogradeInclinationCheck[float64](t)
}
