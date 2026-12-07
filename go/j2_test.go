package orbit

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
)

func pickRates[T Float](r J2Rates[T], field string) (T, error) {
	switch field {
	case "raan_dot":
		return r.RaanDot, nil
	case "argp_dot":
		return r.ArgpDot, nil
	case "mean_anomaly_dot":
		return r.MeanAnomalyDot, nil
	}
	return 0, noValue("field")
}

func j2Replay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "j2_rates", func(_, f string, a []T) (T, error) {
		r, e := NewJ2Rates(a[0], a[1], a[2], a[3], a[4], a[5])
		if e != nil {
			return 0, e
		}
		return pickRates(r, f)
	})
	s := replay(t, "sun_synchronous_inclination", func(_, _ string, a []T) (T, error) {
		return SunSynchronousInclination(a[0], a[1], a[2], a[3], a[4], a[5])
	})
	want := [2]int{58, 22}
	if is32[T]() {
		want = [2]int{56, 23}
	}
	checkCounts(t, [][2]int{{r.rows, r.errorRows}, {s.rows, s.errorRows}}, [][2]int{want, {36, 25}})
	supplemental[T](t, "j2_periods", 6, 143, func(n, f string, a []T, _ uint32) (T, error) {
		switch n {
		case "nodal_period":
			return NodalPeriod(a[0], a[1], a[2], a[3], a[4], a[5])
		case "apsidal_period":
			return ApsidalPeriod(a[0], a[1], a[2], a[3], a[4], a[5])
		case "sun_synchronous_semi_major_axis":
			return SunSynchronousSemiMajorAxis(a[0], a[1], a[2], a[3], a[4], a[5])
		}
		return 0, noValue(f)
	})
}

// supplemental adapts the generated data rows to the existing replay checker.
func supplemental[T Float](t *testing.T, name string, nargs, want int, eval func(string, string, []T, uint32) (T, error)) {
	t.Helper()
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	data, err := os.ReadFile(filepath.Clean("../tests/data/" + name + suffix + ".tsv"))
	if err != nil {
		t.Fatal(err)
	}
	rep := replayReport{}
	c := replayColumns{errorCol: nargs + 2, o: nargs + 3, scale: nargs + 4, k: nargs + 5, x: nargs + 6}
	for _, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(line, "#") || strings.TrimSpace(line) == "" {
			continue
		}
		r := strings.Fields(line)
		if len(r) != nargs+7 {
			t.Fatalf("malformed row: %s", line)
		}
		a, revs := supplementalArgs[T](t, r, nargs)
		y, e := eval(r[0], r[1], a, revs)
		rep.rows++
		if r[c.errorCol] != "-" && r[c.errorCol] != "NoValue" {
			r[c.errorCol] = "InvalidInput:" + r[c.errorCol]
		}
		// TrueAtTime returns a principal angle; compare the oracle modulo a turn.
		if r[0] == "true_at_time" && e == nil && r[c.errorCol] == "-" {
			o, pe := replayNum(r[c.o])
			if pe != nil {
				t.Fatal(pe)
			}
			y = T(o + math.Remainder(float64(y)-o, 2*math.Pi))
		}
		failures, pe := replayCheckRow(&c, r, y, e, &rep)
		if pe != nil {
			t.Fatal(pe)
		}
		for _, f := range failures {
			t.Errorf("%s: %s", line, f)
		}
	}
	var zero T
	t.Logf("%s %T: %+v", name, zero, rep)
	if rep.rows != want {
		t.Errorf("rows %d want %d", rep.rows, want)
	}
}
func TestNewJ2RatesReplay(t *testing.T) { j2Replay[float64](t); j2Replay[float32](t) }
func TestNewJ2RatesProperties(t *testing.T) {
	sample := func(i, e, j float64) J2Rates[float64] {
		r, err := NewJ2Rates(7000., e, i, 398600.4418, j, 6378.137)
		if err != nil {
			t.Fatal(err)
		}
		return r
	}
	low, high, zero, polar := sample(.5, 0, .00108263), sample(2, 0, .00108263), sample(0, 0, .00108263), sample(math.Pi/2, 0, .00108263)
	if low.RaanDot >= 0 || high.RaanDot <= 0 || math.Abs(polar.RaanDot) >= 1e-15*math.Abs(zero.RaanDot) {
		t.Fatal("nodal signs")
	}
	for _, i := range []float64{.5, 2} {
		for _, e := range []float64{0, .01} {
			a, b := sample(i, e, .00108263), sample(i, e, .00216526)
			if math.Float64bits(2*a.RaanDot) != math.Float64bits(b.RaanDot) || math.Float64bits(2*a.ArgpDot) != math.Float64bits(b.ArgpDot) {
				t.Fatal("rates double")
			}
		}
	}
	r := sample(math.Acos(1/math.Sqrt(5)), 0, .00108263)
	if math.Abs(r.ArgpDot) > 1e-12*math.Abs(r.RaanDot) {
		t.Fatal("critical inclination")
	}
	for _, i := range []float64{1.7, 1.75, 1.9, 2.5} {
		for _, e := range []float64{0, .01} {
			r := sample(i, e, .00108263)
			b, err := SunSynchronousInclination(7000., e, r.RaanDot, 398600.4418, .00108263, 6378.137)
			if err != nil || math.Abs(b-i) > 1e-12 {
				t.Fatal(b, err)
			}
		}
	}
}

func j2PeriodsProperties[T Float](t *testing.T) {
	t.Helper()
	for _, v := range [][3]T{{2, 0, 1.7}, {3, .1, 2}, {5, .3, 1}, {8, .5, 2.5}} {
		a, e, i := v[0]*6000, v[1], v[2]
		r, err := NewJ2Rates(a, e, i, 60000, .001, 6000)
		if err != nil {
			t.Fatal(err)
		}
		b, err := SunSynchronousSemiMajorAxis(e, i, r.RaanDot, 60000, .001, 6000)
		if err != nil || abs((b-a)/a) > 512*epsilon[T]() {
			t.Fatal(b, err)
		}
		back, err := SunSynchronousInclination(b, e, r.RaanDot, 60000, .001, 6000)
		if err != nil || abs(back-i) > 512*epsilon[T]()*(1+abs(cos(i)/sin(i))) {
			t.Fatal(back, err)
		}
	}
	a, mu := T(7000), T(60000)
	want := T(2*math.Pi) * a * sqrt(a/mu)
	for _, i := range []T{0, 1, 2} {
		got, err := NodalPeriod(a, 0, i, mu, 0, 6000)
		if err != nil || abs(got-want) > 32*epsilon[T]()*want {
			t.Fatal(got, err)
		}
	}
}

func TestApsidalPeriodAndNodalPeriod(t *testing.T) {
	j2PeriodsProperties[float64](t)
	j2PeriodsProperties[float32](t)
}

func TestNewJ2RatesRejectedInputs(t *testing.T) {
	for _, tc := range []struct {
		a    [6]float64
		name string
	}{{[6]float64{0, 1, -1, 0, math.NaN(), 0}, "a"}, {[6]float64{1, 1, -1, 0, 0, 0}, "e"}, {[6]float64{1, 0, -1, 0, 0, 0}, "i"}, {[6]float64{1, 0, 0, 0, math.NaN(), 0}, "mu"}, {[6]float64{1, 0, 0, 1, math.NaN(), 0}, "j2"}, {[6]float64{1, 0, 0, 1, 0, 0}, "r_eq"}} {
		a := tc.a
		_, err := NewJ2Rates(a[0], a[1], a[2], a[3], a[4], a[5])
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != tc.name {
			t.Fatal(tc.name, err)
		}
	}
	for _, j := range []float64{0, .00108263} {
		_, err := SunSynchronousInclination(7000., 0, 1, 398600.4418, j, 6378.137)
		if !errors.Is(err, ErrNoValue) {
			t.Fatal(err)
		}
	}
	if _, err := NewJ2Rates(7000., 1, .5, 398600.4418, .00108263, 6378.137); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if _, err := SunSynchronousInclination(7000., 1, 1e-7, 398600.4418, .00108263, 6378.137); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
}

func supplementalArgs[T Float](t *testing.T, r []string, nargs int) ([]T, uint32) {
	t.Helper()
	a := make([]T, nargs)
	for i := range a {
		v, e := replayNum(r[i+2])
		if e != nil {
			t.Fatal(e)
		}
		a[i] = T(v)
	}
	var revs uint64
	if r[0] == "phasing" {
		var pe error
		revs, pe = strconv.ParseUint(r[4], 10, 32)
		if pe != nil {
			t.Fatal(pe)
		}
	}
	return a, uint32(revs)
}
