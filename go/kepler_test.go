package orbit

import (
	"errors"
	"math"
	"testing"
)

func keplerReplay[T Float](t *testing.T) {
	t.Helper()
	functions := []struct {
		name       string
		f          pairFunc[T]
		rows, errs int
	}{{"eccentric_from_mean", EccentricFromMean[T], 197, 7}, {"hyperbolic_from_mean", HyperbolicFromMean[T], 105, 7}, {"true_from_parabolic_mean", func(x, _ T) (T, error) { return TrueFromParabolicMean(x) }, 18, 3}, {"parabolic_mean_from_true", func(x, _ T) (T, error) { return ParabolicMeanFromTrue(x) }, 17, 5}, {"true_from_mean", TrueFromMean[T], 48, 6}}
	for i, fn := range functions {
		r := replay(t, fn.name, func(_, _ string, a []T) (T, error) {
			var b T
			if len(a) > 1 {
				b = a[1]
			}
			return fn.f(a[0], b)
		})
		n := fn.errs
		if is32[T]() {
			n = []int{45, 33, 4, 6, 6}[i]
		}
		checkCounts(t, [][2]int{{r.rows, r.errorRows}}, [][2]int{{fn.rows, n}})
	}
	supplemental[T](t, "time_of_flight", 5, 134, func(n, _ string, a []T, _ uint32) (T, error) {
		if n == "time_of_flight" {
			return TimeOfFlight(a[0], a[1], a[2], a[3], a[4])
		}
		return TrueAtTime(a[0], a[1], a[2], a[3], a[4])
	})
}

func TestEccentricFromMeanReplay(t *testing.T) { keplerReplay[float64](t); keplerReplay[float32](t) }

func TestEccentricFromMeanEllipticRoundTrips(t *testing.T) {
	for _, e := range []float64{0, .3, .9, 1 - 1e-9} {
		for _, x := range []float64{1e-8, .5, 2, 3.1, 9, -4} {
			m, err := MeanFromEccentric(x, e)
			if err != nil {
				t.Fatal(err)
			}
			back, err := EccentricFromMean(m, e)
			if err != nil || math.Abs(back-x) > 1e-12*math.Max(math.Abs(x), 1)/math.Sqrt(1-e) {
				t.Fatal(e, x, back, err)
			}
		}
	}
}

func TestHyperbolicFromMeanRoundTrips(t *testing.T) {
	for _, e := range []float64{1 + 1e-9, 1.5, 20} {
		for _, x := range []float64{1e-8, .4, 3, 50, -2} {
			m, err := MeanFromHyperbolic(x, e)
			if err != nil {
				t.Fatal(err)
			}
			back, err := HyperbolicFromMean(m, e)
			if err != nil || math.Abs(back-x) > 1e-12*math.Max(math.Abs(x), 1)/math.Sqrt(e-1) {
				t.Fatal(e, x, back, err)
			}
		}
	}
}

func TestEccentricFromMeanOddAndBounded(t *testing.T) {
	for _, e := range []float64{.1, .5, .99} {
		for _, m := range []float64{.2, 1, 2.5, 7} {
			p, err := EccentricFromMean(m, e)
			n, err2 := EccentricFromMean(-m, e)
			if err != nil || err2 != nil || math.Float64bits(p) != math.Float64bits(-n) || math.Abs(p-m) > e {
				t.Fatal(e, m, p, n, err, err2)
			}
		}
	}
}

func TestEccentricFromMeanParabolicAndDispatch(t *testing.T) {
	for _, m := range []float64{0, 1e-9, .7, 30, -5} {
		nu, err := TrueFromParabolicMean(m)
		if err != nil {
			t.Fatal(err)
		}
		back, err := ParabolicMeanFromTrue(nu)
		if err != nil || math.Abs(back-m) > 1e-13*math.Max(math.Abs(m), 1) {
			t.Fatal(m, back, err)
		}
	}
	for _, m := range []float64{.1, 2, 3} {
		a, err := TrueFromMean(m, 1)
		b, err2 := TrueFromParabolicMean(m)
		c, err3 := TrueFromMean(m, 0)
		if err != nil || err2 != nil || err3 != nil || math.Float64bits(a) != math.Float64bits(b) || math.Abs(c-m) > 4*epsilon[float64]()*math.Abs(m) {
			t.Fatal(a, b, c)
		}
	}
}

func TestEccentricFromMeanErrorCases(t *testing.T) {
	_, err := EccentricFromMean(1., 1)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "e" {
		t.Fatal(err)
	}
	_, err = ParabolicMeanFromTrue(3.2)
	if !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	_, err = ParabolicMeanFromTrue(float32(math.Pi))
	if !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	p, err := ParabolicMeanFromTrue(math.Pi)
	n, err2 := ParabolicMeanFromTrue(-math.Pi)
	if err != nil || err2 != nil || !isFinite(p) || math.Float64bits(n) != math.Float64bits(-p) {
		t.Fatal(p, n, err, err2)
	}
}

func flightProperties[T Float](t *testing.T) {
	t.Helper()
	for _, row := range [][5]T{{0, -2.5, 1, .5, 2.9}, {.3, -3, 3, .3, 2}, {.7, -2, 2.5, 1, -1}, {1, -2.5, 1, .5, 2.9}, {1.5, -1, 1.5, .2, 1.8}, {3, -1.2, 1, .3, 1.5}} {
		e := row[0]
		for _, pair := range [][2]T{{row[1], row[2]}, {row[3], row[4]}} {
			a, b := pair[0], pair[1]
			dt, err := TimeOfFlight(T(7000), e, a, b, 60000)
			if err != nil {
				t.Fatal(err)
			}
			back, err := TrueAtTime(T(7000), e, a, dt, 60000)
			if err != nil || math.Abs(math.Remainder(float64(back-b), 2*math.Pi)) > 512*float64(epsilon[T]())*(1+math.Abs(float64(b))) {
				t.Fatal(e, back, b, err)
			}
			if e < 1 {
				there, err := TimeOfFlight(T(7000), e, b, a, 60000)
				q := (1 - e) * (1 + e)
				n := sqrt(60000 * q * q * q / T(7000*7000*7000))
				period := T(2*math.Pi) / n
				if err != nil || abs((dt+there)-period) > 512*epsilon[T]()*period {
					t.Fatal(e, dt, there, err)
				}
			}
		}
	}
}

func TestEccentricFromMeanTimeRoundTripAndPeriodSum(t *testing.T) {
	flightProperties[float64](t)
	flightProperties[float32](t)
}
