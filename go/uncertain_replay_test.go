package orbit

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// replayRunner returns value, plain value and gradient of a reference function at v
// (standard deviation 0.01 for every input). A nil runner means the function is not in this group.
type replayRunner func(v []float64) (value, plain float64, gradient []float64, err error)

func pad(v []float64, n int) []float64 {
	out := make([]float64, n)
	copy(out, v)
	return out
}

func std(n int) []float64 {
	s := make([]float64, n)
	for i := range s {
		s[i] = 0.01
	}
	return s
}

func fromProp(p Propagated[float64], err error, plain float64, perr error) (value, plainOut float64, grad []float64, failure error) {
	if perr != nil {
		return 0, 0, nil, perr
	}
	return p.Output.Value, plain, p.Gradient, err
}

// smoothRunners lists the functions of this group. The next group adds its own map.
func smoothRunners() map[string]replayRunner {
	m := map[string]replayRunner{}
	add := func(name string, n int, prop func([]float64, []float64, [][]float64) (Propagated[float64], error), plain func([]float64) (float64, error)) {
		m[name] = func(v []float64) (float64, float64, []float64, error) {
			v = pad(v, n)
			p, err := prop(v, std(n), nil)
			pl, perr := plain(v)
			return fromProp(p, err, pl, perr)
		}
	}
	add("true_from_eccentric", 2, TrueFromEccentricPropagate[float64], func(v []float64) (float64, error) { return TrueFromEccentric(v[0], v[1]) })
	add("eccentric_from_true", 2, EccentricFromTruePropagate[float64], func(v []float64) (float64, error) { return EccentricFromTrue(v[0], v[1]) })
	add("true_from_hyperbolic", 2, TrueFromHyperbolicPropagate[float64], func(v []float64) (float64, error) { return TrueFromHyperbolic(v[0], v[1]) })
	add("true_from_parabolic_mean", 1, TrueFromParabolicMeanPropagate[float64], func(v []float64) (float64, error) { return TrueFromParabolicMean(v[0]) })
	add("flight_path_angle", 2, FlightPathAnglePropagate[float64], func(v []float64) (float64, error) { return FlightPathAngle(v[0], v[1]) })
	add("radius_at_true", 3, RadiusAtTruePropagate[float64], func(v []float64) (float64, error) { return RadiusAtTrue(v[0], v[1], v[2]) })
	add("speed_at_true", 4, SpeedAtTruePropagate[float64], func(v []float64) (float64, error) { return SpeedAtTrue(v[0], v[1], v[2], v[3]) })
	add("plane_change", 2, PlaneChangePropagate[float64], func(v []float64) (float64, error) { return PlaneChange(v[0], v[1]) })
	add("departure_delta_v", 3, DepartureDeltaVPropagate[float64], func(v []float64) (float64, error) { return DepartureDeltaV(v[0], v[1], v[2]) })
	add("rendezvous_phase_angle", 3, RendezvousPhaseAnglePropagate[float64], func(v []float64) (float64, error) { return RendezvousPhaseAngle(v[0], v[1], v[2]) })
	for i, name := range []string{"hohmann:dv1", "hohmann:dv2", "hohmann:tof"} {
		m[name] = func(v []float64) (float64, float64, []float64, error) {
			v = pad(v, 3)
			h, err := NewHohmannPropagate(v, std(3), nil)
			pl, perr := NewHohmann(v[0], v[1], v[2])
			if perr != nil || err != nil {
				return 0, 0, nil, errors.Join(perr, err)
			}
			p := []Propagated[float64]{h.Dv1, h.Dv2, h.Tof}[i]
			return p.Output.Value, []float64{pl.Dv1, pl.Dv2, pl.Tof}[i], p.Gradient, nil
		}
	}
	return m
}

func closeTo(a, b float64) bool {
	if b == 0 {
		return math.Abs(a) <= 1e-13
	}
	return math.Abs(a-b) <= 1e-9*math.Abs(b)
}

// Scenario: Smooth reference replay and Reference table integrity.
func TestSmoothReferenceReplay(t *testing.T) {
	raw, err := os.ReadFile(repoPath(t, "tests/data/uncertain_reference.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	if copyRaw, err := os.ReadFile("testdata/uncertain_reference.tsv"); err == nil && !bytes.Equal(raw, copyRaw) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
	runners, rows := smoothRunners(), 0
	for k, r := range seamRunners() {
		runners[k] = r
	}
	for _, line := range strings.Split(string(raw), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		run, ok := runners[f[0]]
		if !ok {
			continue
		}
		slot, perr := strconv.Atoi(f[1])
		if perr != nil {
			t.Fatal(perr)
		}
		var v []float64
		for _, s := range strings.Split(f[2], ",") {
			x, xerr := strconv.ParseFloat(s, 64)
			if xerr != nil {
				t.Fatal(xerr)
			}
			v = append(v, x)
		}
		want, perr := strconv.ParseFloat(f[3], 64)
		if perr != nil {
			t.Fatal(perr)
		}
		wantD, perr := strconv.ParseFloat(f[4], 64)
		if perr != nil {
			t.Fatal(perr)
		}
		value, plain, g, err := run(v)
		if err != nil {
			t.Fatalf("%s %v: %v", f[0], v, err)
		}
		if math.Float64bits(value) != math.Float64bits(plain) || !closeTo(value, want) || !closeTo(g[slot], wantD) {
			t.Fatalf("%s %v slot %d: value %v plain %v want %v; d %v want %v", f[0], v, slot, value, plain, want, g[slot], wantD)
		}
		rows++
	}
	if rows < 59 {
		t.Fatalf("rows replayed: %d", rows)
	}
}

// Scenario: Smooth input uncertainties.
func TestSmoothUAndDiagnostics(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }
	// Exact inputs contribute no variance, and all-exact results have zero deviation.
	exact, err := RadiusAtTrueU(m(7, 0), m(0.1, 0), m(0.5, 0))
	pl, epl := RadiusAtTrue(7.0, 0.1, 0.5)
	if epl != nil {
		t.Fatal(epl)
	}
	if err != nil || exact.StdDev != 0 || exact.Value != pl {
		t.Fatal(exact, err)
	}
	mixed, emixed := RadiusAtTrueU(m(7, 0.01), m(0.1, 0), m(0.5, 0))
	if emixed != nil {
		t.Fatal(emixed)
	}
	prop, eprop := RadiusAtTruePropagate([]float64{7, 0.1, 0.5}, []float64{0.01, 0, 0}, [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}})
	if eprop != nil {
		t.Fatal(eprop)
	}
	if mixed.StdDev != prop.Output.StdDev || mixed.StdDev <= 0 {
		t.Fatal(mixed, prop)
	}
	// A linked pair: a full correlation of p and mu doubles the deviation of a ratio-free sum.
	lk, err := SpeedAtTruePropagate([]float64{7, 0.1, 0.5, 400}, []float64{0.1, 0, 0, 1}, [][]float64{{1, 0, 0, 1}, {0, 1, 0, 0}, {0, 0, 1, 0}, {1, 0, 0, 1}})
	ind, eind := SpeedAtTruePropagate([]float64{7, 0.1, 0.5, 400}, []float64{0.1, 0, 0, 1}, nil)
	if eind != nil {
		t.Fatal(eind)
	}
	if err != nil || lk.Output.StdDev == ind.Output.StdDev {
		t.Fatal(lk, ind, err)
	}
}

// Scenario: Smooth diagnostic parity.
func TestSmoothDiagnostics(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }
	w, ew := TrueFromEccentricU(m(0.5, 0), m(0.01, 0.01))
	if ew != nil {
		t.Fatal(ew)
	}
	if w.Warning == nil || w.Warning.String() != "near_limit: e" || w.Err != nil {
		t.Fatal(w)
	}
	h, err := TrueFromHyperbolicU(m(0.5, 0), m(1.01, 0.01))
	if err != nil || h.Warning == nil || h.Warning.Input != "e" {
		t.Fatal(h, err)
	}
	var ie *InvalidInputError
	if _, err = TrueFromEccentricU(m(0.5, 0), m(1.5, 0)); !errors.As(err, &ie) || !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	var bs *BadStdDevError
	if _, err = TrueFromEccentricPropagate([]float64{0.5, 0.3}, []float64{-1, 0}, nil); !errors.As(err, &bs) || bs.Input != "eccentric_anomaly" {
		t.Fatal(err)
	}
	var bc *BadCorrelationError
	if _, err = TrueFromEccentricPropagate([]float64{0.5, 0.3}, []float64{1, 0}, [][]float64{{1, 2}, {2, 1}}); !errors.As(err, &bc) {
		t.Fatal(err)
	}
	// An infinite slope is unavailable, with a NaN output and the reason.
	_, err = PlaneChangePropagate([]float64{1, 0}, []float64{0.1, 0.1}, nil)
	if err != nil {
		t.Fatal(err)
	}
	var un *UnavailableError
	if _, err = SpeedAtTruePropagate([]float64{1, 0, math.Pi, 1}, []float64{0.1, 0.1, 0.1, 0.1}, nil); err != nil && !errors.As(err, &un) {
		t.Fatal(err)
	}
	hu, err := NewHohmannU(m(7000, 0), m(42000, 0), m(398600, 0))
	if err != nil || hu.Dv1.StdDev != 0 || hu.Tof.StdDev != 0 {
		t.Fatal(hu, err)
	}
}
