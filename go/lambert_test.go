package orbit

import (
	"errors"
	"math"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-orbit-rust/go/internal/fixture"
)

var lambertFields = []string{"v1_x", "v1_y", "v1_z", "v2_x", "v2_y", "v2_z"}

func lambertPick[T Float](l Lambert[T], field string) T {
	return [6]T{l.V1[0], l.V1[1], l.V1[2], l.V2[0], l.V2[1], l.V2[2]}[slices.Index(lambertFields, field)]
}

func lambertDirection(s string) Direction {
	if s == "prograde" {
		return DirectionPrograde
	}
	return DirectionRetrograde
}

// Given generated zero-revolution rows, when solved, then both precisions meet O/X and error checks.
func TestNewLambertReplay(t *testing.T) {
	lambertReplay[float64](t)
	lambertReplay[float32](t)
}

func lambertReplay[T Float](t *testing.T) {
	t.Helper()
	rep := replay(t, "lambert", func(option, field string, a []T) (T, error) {
		l, err := NewLambert([3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}, a[6], a[7], lambertDirection(option))
		return lambertPick(l, field), err
	})
	if rep.rows != 164 || rep.errorRows != 32 {
		t.Fatalf("counts %+v", rep)
	}
}

// Given generated multi-revolution and bound tables, when replayed, then all rows meet their bounds.
func TestLambertMultiMinEnergyParabolicTimeReplay(t *testing.T) {
	for _, name := range []string{"lambert_multi", "lambert_bounds"} {
		lambertDataReplay[float64](t, name, "", map[string]int{"lambert_multi": 1224, "lambert_bounds": 174}[name])
		lambertDataReplay[float32](t, name, "_f32", map[string]int{"lambert_multi": 1224, "lambert_bounds": 174}[name])
	}
}

func lambertDataReplay[T Float](t *testing.T, name, suffix string, want int) {
	t.Helper()
	table, err := fixture.Read(filepath.Join("..", "tests", "data", name+suffix+".tsv"))
	if err != nil {
		t.Fatal(err)
	}
	num := func(s string) T {
		bits := 64
		if is32[T]() {
			bits = 32
		}
		v, e := strconv.ParseFloat(s, bits)
		if e != nil {
			t.Fatal(e)
		}
		return T(v)
	}
	vector := func(s string) [3]T { c := strings.Split(s, ","); return [3]T{num(c[0]), num(c[1]), num(c[2])} }
	c := replayColumns{errorCol: 9, o: 10, scale: 11, k: 12, x: 13}
	var rep replayReport
	for i, r := range table.Rows {
		y, e := lambertDataValue(t, r, num, vector)
		rep.rows++
		row := slices.Clone(r)
		if row[9] != "-" && row[9] != "NoValue" {
			row[9] = "InvalidInput:" + row[9]
		}
		fails, checkErr := replayCheckRow(c, row, y, e, &rep)
		if checkErr != nil {
			t.Fatal(checkErr)
		}
		if len(fails) > 0 {
			t.Errorf("%s%s row %d: %v", name, suffix, i+1, fails)
		}
	}
	wantErrors := 30
	if name == "lambert_multi" {
		wantErrors = 72
	}
	if rep.rows != want || rep.errorRows != wantErrors {
		t.Errorf("counts %+v", rep)
	}
	t.Logf("%s%s: rows %d errors %d X %d worst %.3g", name, suffix, rep.rows, rep.errorRows, rep.xRows, rep.worst)
}

func lambertDataValue[T Float](t *testing.T, r []string, num func(string) T, vector func(string) [3]T) (T, error) {
	t.Helper()
	r1, r2, mu, d := vector(r[2]), vector(r[3]), num(r[5]), lambertDirection(r[6])
	var y T
	var e error
	switch r[0] {
	case "lambert_multi":
		n, parseErr := strconv.ParseUint(r[7], 10, 32)
		if parseErr != nil {
			t.Fatal(parseErr)
		}
		var l Lambert[T]
		l, e = LambertMulti(r1, r2, num(r[4]), mu, d, uint32(n), r[8] == "1")
		_, field, _ := strings.Cut(r[1], "/")
		y = lambertPick(l, field)
	case "lambert_min_energy":
		var time T
		y, time, e = LambertMinEnergy(r1, r2, mu, d)
		if r[1] == "t_m" {
			y = time
		}
	default:
		y, e = LambertParabolicTime(r1, r2, mu, d)
	}
	return y, e
}

func lambertCases[T Float]() []struct {
	r1, r2 [3]T
	tof    T
} {
	out := make([]struct {
		r1, r2 [3]T
		tof    T
	}, 0, 6)
	for _, deg := range []T{90, 135, 179, 30} {
		theta := deg * T(math.Pi) / 180
		out = append(out, struct {
			r1, r2 [3]T
			tof    T
		}{[3]T{1, 0, 0}, [3]T{cos(theta), sin(theta), 0}, 2})
	}
	return append(out, struct {
		r1, r2 [3]T
		tof    T
	}{[3]T{1, 0, 0}, [3]T{0, 1, 1}, 3}, struct {
		r1, r2 [3]T
		tof    T
	}{[3]T{1, 0, 0}, [3]T{0, 2, 0}, T(1) / 10})
}

// Given noncollinear transfers, when solved, then angular momentum and energy are conserved and precisions agree.
func TestNewLambertAngularMomentumEnergyAndF32(t *testing.T) {
	for i, c := range lambertCases[float64]() {
		s := lambertCases[float32]()[i]
		for _, d := range []Direction{DirectionPrograde, DirectionRetrograde} {
			l, err := NewLambert(c.r1, c.r2, c.tof, 1, d)
			if err != nil {
				t.Fatal(err)
			}
			h1, h2 := Cross(c.r1, l.V1), Cross(c.r2, l.V2)
			e1, e2 := Dot(l.V1, l.V1)/2-1/Norm(c.r1), Dot(l.V2, l.V2)/2-1/Norm(c.r2)
			if Norm(Sub(h1, h2)) > 1e-11*Norm(h1) || math.Abs(e1-e2) > 1e-11*math.Max(math.Abs(e1), math.Abs(e2)) {
				t.Fatal("invariants", c, d, l)
			}
			if c.tof < 1 && e1 <= 0 {
				t.Fatal("short transfer must be hyperbolic")
			}
			f, err := NewLambert(s.r1, s.r2, s.tof, 1, d)
			if err != nil {
				t.Fatal(err)
			}
			for j, p := range [][3]float64{l.V1, l.V2} {
				q := [][3]float32{f.V1, f.V2}[j]
				if Norm(Sub(p, [3]float64{float64(q[0]), float64(q[1]), float64(q[2])})) > 1e-3*Norm(p) {
					t.Fatal("precision agreement")
				}
			}
		}
	}
}

// Given quarter-circle endpoints, when directions and endpoints change, then velocities have the expected orientation.
func TestNewLambertQuarterCircleAndLongWay(t *testing.T) {
	r1, r2 := [3]float64{1, 0, 0}, [3]float64{0, 1, 0}
	l, e := NewLambert(r1, r2, math.Pi/2, 1, DirectionPrograde)
	if e != nil {
		t.Fatal(e)
	}
	if Norm(Sub(l.V1, [3]float64{0, 1, 0})) >= 1e-12 || Norm(Sub(l.V2, [3]float64{-1, 0, 0})) >= 1e-12 {
		t.Fatal(l)
	}
	long, e := NewLambert(r1, r2, math.Pi/2, 1, DirectionRetrograde)
	if e != nil || long.V1[1] >= 0 {
		t.Fatal(long, e)
	}
	reverse, e := NewLambert(r2, r1, math.Pi/2, 1, DirectionRetrograde)
	if e != nil || Norm(Add(reverse.V1, l.V2)) >= 1e-12 || Norm(Add(reverse.V2, l.V1)) >= 1e-12 {
		t.Fatal(reverse, e)
	}
	for _, d := range []Direction{DirectionPrograde, DirectionRetrograde} {
		for _, right := range []bool{false, true} {
			for _, tof := range []float64{0.01, 2, 20} {
				expected, e := NewLambert(r1, r2, tof, 1, d)
				if e != nil {
					t.Fatal(e)
				}
				got, e := LambertMulti(r1, r2, tof, 1, d, 0, right)
				if e != nil {
					t.Fatal(e)
				}
				for j, v := range append(got.V1[:], got.V2[:]...) {
					if math.Float64bits(v) != math.Float64bits(append(expected.V1[:], expected.V2[:]...)[j]) {
						t.Fatal("zero revolution bits")
					}
				}
			}
		}
	}
}

// Given invalid inputs, when checked together, then errors.As identifies the first argument in Rust order.
func TestNewLambertInvalidAndCollinearInputs(t *testing.T) {
	r1, r2 := [3]float64{1, 0, 0}, [3]float64{0, 1, 0}
	check := func(a, b [3]float64, tof, mu float64, want string) {
		t.Helper()
		for _, n := range []uint32{0, 1} {
			_, e := LambertMulti(a, b, tof, mu, DirectionPrograde, n, false)
			if msg := replayCheckError(want, e); msg != "" {
				t.Error(msg)
			}
		}
	}
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		check(r1, r2, bad, 1, "InvalidInput:tof")
		check(r1, r2, 1, bad, "InvalidInput:mu")
	}
	for _, bad := range [][3]float64{{}, {1, math.NaN(), 0}, {0, 1, math.Inf(1)}} {
		check(bad, bad, 0, 0, "InvalidInput:r1")
		check(r1, bad, 0, 0, "InvalidInput:r2")
	}
	for _, b := range [][3]float64{{2, 0, 0}, {-1, 0, 0}} {
		check(r1, b, 1, 1, "NoValue")
	}
	_, e := NewLambert(r1, r2, 0.0, 1, DirectionPrograde)
	var in *InvalidInputError
	if !errors.As(e, &in) || in.Name != "tof" {
		t.Fatal(e)
	}
}

// Given cancellation-prone endpoints, when independently integrated, then transfer time and both endpoint vectors agree.
func TestNewLambertPropagationThroughCancellationCases(t *testing.T) {
	check := func(r2 [3]float64, tof float64, d Direction) {
		t.Helper()
		l, e := NewLambert([3]float64{1, 0, 0}, r2, tof, 1, d)
		if e != nil {
			t.Fatal(e)
		}
		state := [6]float64{1, 0, 0, l.V1[0], l.V1[1], l.V1[2]}
		dt := tof / 2048
		for range 2048 {
			k1 := lambertDerivative(state)
			a := state
			for i := range a {
				a[i] = state[i] + dt*k1[i]/2
			}
			k2 := lambertDerivative(a)
			for i := range a {
				a[i] = state[i] + dt*k2[i]/2
			}
			k3 := lambertDerivative(a)
			for i := range a {
				a[i] = state[i] + dt*k3[i]
			}
			k4 := lambertDerivative(a)
			for i := range state {
				state[i] += dt * (k1[i] + 2*k2[i] + 2*k3[i] + k4[i]) / 6
			}
		}
		if Norm(Sub([3]float64{state[0], state[1], state[2]}, r2)) >= 2e-11 || Norm(Sub([3]float64{state[3], state[4], state[5]}, l.V2)) >= 2e-11*Norm(l.V2) {
			t.Fatal("integrated endpoint", state, r2, l)
		}
	}
	for _, delta := range []float64{1e-4, 1e-6, 1e-8} {
		for _, d := range []Direction{DirectionPrograde, DirectionRetrograde} {
			check([3]float64{-math.Cos(delta), math.Sin(delta), 0}, 3, d)
		}
	}
	for _, angle := range []float64{0.02, 0.002} {
		for _, tof := range []float64{angle, angle / 100} {
			check([3]float64{math.Cos(angle), math.Sin(angle), 0}, tof, DirectionPrograde)
		}
	}
}

func lambertDerivative(s [6]float64) [6]float64 {
	radius := math.Sqrt(s[0]*s[0] + s[1]*s[1] + s[2]*s[2])
	factor := -1 / (radius * radius * radius)
	return [6]float64{s[3], s[4], s[5], factor * s[0], factor * s[1], factor * s[2]}
}
