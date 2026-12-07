package orbit

import (
	"errors"
	"math"
	"testing"
)

type pairFunc[T Float] func(a, b T) (T, error)

type namedPair[T Float] struct {
	name string
	f    pairFunc[T]
}

func anomalyFunctions[T Float]() []namedPair[T] {
	return []namedPair[T]{
		{"true_from_eccentric", TrueFromEccentric[T]},
		{"eccentric_from_true", EccentricFromTrue[T]},
		{"mean_from_eccentric", MeanFromEccentric[T]},
		{"true_from_hyperbolic", TrueFromHyperbolic[T]},
		{"hyperbolic_from_true", HyperbolicFromTrue[T]},
		{"mean_from_hyperbolic", MeanFromHyperbolic[T]},
	}
}

func replayAll[T Float](t *testing.T) [][2]int {
	t.Helper()
	counts := make([][2]int, 0, 6)
	for _, fn := range anomalyFunctions[T]() {
		counts = append(counts, replayCounts(t, fn.name, fn.f))
	}
	return counts
}

func checkCounts(t *testing.T, got, want [][2]int) {
	t.Helper()
	if len(got) != len(want) {
		t.Fatalf("counts: got %v, want %v", got, want)
	}
	for i := range want {
		if got[i] != want[i] {
			t.Errorf("function %d: (rows, error rows) got %v, want %v", i, got[i], want[i])
		}
	}
}

func TestReplayAnomalyFloat64(t *testing.T) {
	want := [][2]int{{217, 7}, {217, 7}, {217, 7}, {167, 7}, {99, 19}, {166, 18}}
	checkCounts(t, replayAll[float64](t), want)
}

func TestReplayAnomalyFloat32(t *testing.T) {
	want := [][2]int{{217, 49}, {217, 49}, {217, 49}, {167, 39}, {99, 35}, {167, 63}}
	checkCounts(t, replayAll[float32](t), want)
}

func near(a, b, k float64) bool {
	return math.Abs(a-b) <= k*epsilon[float64]()*math.Max(math.Abs(b), 1)
}

func TestEccentricFromTrueCircleIsTheIdentity(t *testing.T) {
	for _, x := range []float64{-7, -1, 0, 0.5, 3, 100} {
		for _, fn := range anomalyFunctions[float64]()[:3] {
			y, err := fn.f(x, 0)
			if err != nil || math.Float64bits(y) != math.Float64bits(x) {
				t.Errorf("%s(%v, 0) = %v, %v", fn.name, x, y, err)
			}
		}
	}
}

func TestEccentricFromTrueRoundTripsKeepTheTurns(t *testing.T) {
	for _, e := range []float64{0.1, 0.5, 0.9, 0.999999} {
		for _, x := range []float64{-20, -3, -0.25, 0, 1e-9, 2, 3.1, 13} {
			nu, err := TrueFromEccentric(x, e)
			if err != nil || math.Abs(nu-x) >= math.Pi {
				t.Fatalf("e=%v x=%v nu=%v %v", e, x, nu, err)
			}
			back, err := EccentricFromTrue(nu, e)
			if err != nil || !near(back, x, 1e6) {
				t.Errorf("e=%v x=%v back=%v %v", e, x, back, err)
			}
		}
	}
	for _, e := range []float64{1.000001, 1.5, 4} {
		for _, h := range []float64{-5, -0.5, 0, 1e-8, 0.75, 3} {
			nu, err := TrueFromHyperbolic(h, e)
			if err != nil {
				t.Fatal(err)
			}
			back, err := HyperbolicFromTrue(nu, e)
			if err != nil || !near(back, h, 1e8) {
				t.Errorf("e=%v h=%v back=%v %v", e, h, back, err)
			}
		}
	}
}

func TestEccentricFromTrueSeriesJoinClosedForms(t *testing.T) {
	x := 1.0
	if !near(oddTail(x, -1), x-math.Sin(x), 8) || !near(oddTail(x, 1), math.Sinh(x)-x, 8) {
		t.Error("series differ from the closed forms")
	}
	next := 1 + epsilon[float64]()
	for _, tc := range []struct {
		f pairFunc[float64]
		e float64
	}{{MeanFromEccentric[float64], 0.7}, {MeanFromHyperbolic[float64], 1.7}} {
		below, e1 := tc.f(1, tc.e)
		above, e2 := tc.f(next, tc.e)
		if e1 != nil || e2 != nil || !near(above, below, 8) {
			t.Errorf("join at 1: %v %v", below, above)
		}
	}
}

func TestEccentricFromTrueRelativeAccuracyNearTheParabola(t *testing.T) {
	// e = 1 - 2^-30 is exact; every term of the reference is positive.
	e := 1 - 1/1073741824.0
	x := 1e-4
	x3 := x * x * x
	tail := x3/6 - x3*x*x/120 + x3*x3*x/5040
	got, err := MeanFromEccentric(x, e)
	if err != nil || !near(got, T64((1-e)*x)+T64(e*tail), 8) {
		t.Errorf("elliptic: %v %v", got, err)
	}
	eh := 1 + 1/1073741824.0
	tailH := x3/6 + x3*x*x/120 + x3*x3*x/5040
	gotH, err := MeanFromHyperbolic(x, eh)
	if err != nil || !near(gotH, T64((eh-1)*x)+T64(eh*tailH), 8) {
		t.Errorf("hyperbolic: %v %v", gotH, err)
	}
}

// T64 stops fusion of a product that feeds a sum.
func T64(v float64) float64 { return v }

func TestHyperbolicFromTrueDomains(t *testing.T) {
	invalidName := func(err error, name string) bool {
		var in *InvalidInputError
		return errors.As(err, &in) && in.Name == name && errors.Is(err, ErrInvalidInput)
	}
	_, err := TrueFromEccentric(1.0, 1)
	if !invalidName(err, "e") {
		t.Error(err)
	}
	_, err = MeanFromEccentric(float32(math.NaN()), 0.5)
	if !invalidName(err, "eccentric_anomaly") {
		t.Error(err)
	}
	_, err = TrueFromHyperbolic(1.0, 1)
	if !invalidName(err, "e") {
		t.Error(err)
	}
	for _, f := range []func() (float64, error){
		func() (float64, error) { return HyperbolicFromTrue(3.2, 1.5) },
		func() (float64, error) { return HyperbolicFromTrue(2.31, 1.5) },
		func() (float64, error) { return MeanFromHyperbolic(800.0, 1.5) },
	} {
		if _, err := f(); !errors.Is(err, ErrNoValue) {
			t.Errorf("want NoValue, got %v", err)
		}
	}
}

func TestEccentricFromTrueEllipticRoundTrips(t *testing.T) {
	for _, e := range []float64{0, 0.3, 0.9, 0.999999, 1 - 1/1073741824.0} {
		for _, x := range []float64{-40, -2, -1e-7, 0, 0.4, 1, 3, 9.5, 1e3} {
			nu, err := TrueFromEccentric(x, e)
			if err != nil || math.Abs(nu-x) >= math.Pi {
				t.Fatalf("e=%v x=%v nu=%v %v", e, x, nu, err)
			}
			back, err := EccentricFromTrue(nu, e)
			cond := 1 / math.Sqrt(1-e)
			if err != nil || math.Abs(back-x) > 64*epsilon[float64]()*cond*math.Max(math.Abs(x), 1) {
				t.Errorf("e=%v x=%v back=%v", e, x, back)
			}
			minus, err := TrueFromEccentric(-x, e)
			if err != nil {
				t.Fatal(err)
			}
			if math.Float64bits(minus) != math.Float64bits(-nu) {
				t.Errorf("odd: e=%v x=%v", e, x)
			}
		}
	}
}

func TestEccentricFromTrueMeanAnomalyRises(t *testing.T) {
	for _, e := range []float64{0.1, 0.9, 0.999999999} {
		last := -1.0
		for j := 0; j <= 157; j++ {
			x := float64(j) * 0.02
			m, err := MeanFromEccentric(x, e)
			if err != nil || m < last || m > x {
				t.Fatalf("e=%v x=%v m=%v %v", e, x, m, err)
			}
			last = m
		}
	}
}

func TestHyperbolicFromTrueRelations(t *testing.T) {
	for _, e := range []float64{1.000001, 1.5, 3, 50} {
		asymptote := 2 * math.Atan2(math.Sqrt(e+1), math.Sqrt(e-1))
		last := -1.0
		for _, h := range []float64{0, 1e-6, 0.3, 1, 2.5, 8, 30} {
			nu, err := TrueFromHyperbolic(h, e)
			if err != nil || math.Abs(nu) >= asymptote+4*epsilon[float64]() {
				t.Fatalf("e=%v h=%v nu=%v %v", e, h, nu, err)
			}
			if h < 8 {
				back, backErr := HyperbolicFromTrue(nu, e)
				if backErr != nil || math.Abs(back-h) > 1e-9*math.Max(h, 1e-6) {
					t.Errorf("e=%v h=%v back=%v %v", e, h, back, backErr)
				}
			}
			m, err := MeanFromHyperbolic(h, e)
			if err != nil || m < last {
				t.Errorf("e=%v h=%v m=%v %v", e, h, m, err)
			}
			last = m
		}
	}
	if _, err := HyperbolicFromTrue(3.0, 1.5); !errors.Is(err, ErrNoValue) {
		t.Errorf("want NoValue, got %v", err)
	}
}

func TestReplayFloat32AgreesWithFloat64(t *testing.T) {
	for _, e := range []float32{0, 0.25, 0.75} {
		for _, x := range []float32{0, 0.01, 0.5, 2, 6} {
			a1, err := TrueFromEccentric(x, e)
			if err != nil {
				t.Fatal(err)
			}
			b1, err := TrueFromEccentric(float64(x), float64(e))
			if err != nil {
				t.Fatal(err)
			}
			a2, err := MeanFromEccentric(x, e)
			if err != nil {
				t.Fatal(err)
			}
			b2, err := MeanFromEccentric(float64(x), float64(e))
			if err != nil {
				t.Fatal(err)
			}
			a3, err := TrueFromHyperbolic(x, e+1.5)
			if err != nil {
				t.Fatal(err)
			}
			b3, err := TrueFromHyperbolic(float64(x), float64(e+1.5))
			if err != nil {
				t.Fatal(err)
			}
			for i, p := range [][2]float64{{float64(a1), b1}, {float64(a2), b2}, {float64(a3), b3}} {
				if math.Abs(p[0]-p[1]) > 16*float64(epsilon[float32]())*math.Max(math.Abs(p[1]), 1) {
					t.Errorf("case %d: %v %v", i, x, e)
				}
			}
		}
	}
	if m, err := MeanFromHyperbolic(float32(80), 1.5); err != nil || !isFinite(m) {
		t.Errorf("%v %v", m, err)
	}
}
