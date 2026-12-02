package orbit

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

// Given the generated fixtures, when propagation runs, then O/X bounds and errors hold.
func propagationReplay[T Float](t *testing.T) {
	t.Helper()
	chi := replay(t, "universal_anomaly", func(_, _ string, a []T) (T, error) { return UniversalAnomaly(a[0], a[1], a[2], a[3], a[4]) })
	prop := replay(t, "propagate", func(_, field string, a []T) (T, error) {
		s, err := Propagate(State[T]{[3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}}, a[6], a[7])
		if err != nil {
			return 0, err
		}
		return stateVals(s)[strings.Index("rv", field[:1])*3+strings.Index("xyz", field[2:])], nil
	})
	if chi.rows != 38 || chi.errorRows != 17 || prop.rows != 152 || prop.errorRows != 26 {
		t.Fatalf("unexpected reports: %+v %+v", chi, prop)
	}
}

func TestPropagateReplayF64(t *testing.T) { propagationReplay[float64](t) }
func TestPropagateReplayF32(t *testing.T) { propagationReplay[float32](t) }

func propagationAt(t *testing.T, s State[float64], dt float64) State[float64] {
	t.Helper()
	got, err := Propagate(s, dt, 1)
	if err != nil {
		t.Fatal(err)
	}
	return got
}

// Given every conic, when time reverses or adds, then the states agree.
func TestPropagateProperties(t *testing.T) {
	for _, v := range [][3]float64{{0, 1, 0}, {.3, 1.1, .2}, {0, math.Sqrt2, 0}, {.5, 2, .1}} {
		s := State[float64]{[3]float64{1, 0, 0}, v}
		// forward_then_back and time_adds, with the Rust per-component tolerances.
		for _, steps := range [][3]float64{{2.5, -2.5, 1e-12}, {1.5, 2, 1e-11}} {
			got := propagationAt(t, propagationAt(t, s, steps[0]), steps[1])
			want := propagationAt(t, s, steps[0]+steps[1])
			for i, y := range stateVals(got) {
				equinoctialClose(t, y, stateVals(want)[i], steps[2])
			}
		}
	}
}

// Given invalid inputs, when checked, then errors.As exposes the first Rust input name.
func TestUniversalAnomalyRejectedInputs(t *testing.T) {
	nan := math.NaN()
	for i, a := range [][5]float64{{0, nan, nan, nan, 0}, {1, nan, nan, nan, 0}, {1, 0, nan, nan, 0}, {1, 0, 1, nan, 0}, {1, 0, 1, 1, 0}} {
		_, err := UniversalAnomaly(a[0], a[1], a[2], a[3], a[4])
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != strings.Fields("r0 rv0 alpha dt mu")[i] {
			t.Fatalf("argument %d: %v", i, err)
		}
	}
}

// Given J2 oracle rows, when both types run, then all fields and error names match.
func secularReplay[T Float](t *testing.T) {
	t.Helper()
	supplemental[T](t, "j2_propagation", 10, 221, func(_, field string, a []T, _ uint32) (T, error) {
		c, err := PropagateJ2Secular(Classical[T]{a[0], a[1], a[2], a[3], a[4], a[5]}, a[6], a[7], a[8], a[9])
		if err == nil && (c.Raan < 0 || c.Raan >= T(2*math.Pi) || c.Argp < 0 || c.Argp >= T(2*math.Pi) || c.Nu <= -T(math.Pi) || c.Nu > T(math.Pi)) {
			t.Fatal("angle range", c)
		}
		return map[string]T{"p": c.P, "e": c.E, "i": c.I, "raan": c.Raan, "argp": c.Argp, "nu": c.Nu}[field], err
	})
}

func TestPropagateJ2SecularReplay(t *testing.T) { secularReplay[float64](t); secularReplay[float32](t) }

// Given the Rust public modules, when their function set changes, then every Go port must match.
func rustGoPropagationPorts() map[string]any {
	return map[string]any{
		"true_from_eccentric":             TrueFromEccentric[float64],
		"eccentric_from_true":             EccentricFromTrue[float64],
		"mean_from_eccentric":             MeanFromEccentric[float64],
		"true_from_hyperbolic":            TrueFromHyperbolic[float64],
		"hyperbolic_from_true":            HyperbolicFromTrue[float64],
		"mean_from_hyperbolic":            MeanFromHyperbolic[float64],
		"classical_to_state":              ClassicalToState[float64],
		"state_to_classical":              StateToClassical[float64],
		"classical_to_delaunay":           ClassicalToDelaunay[float64],
		"delaunay_to_classical":           DelaunayToClassical[float64],
		"flight_path_angle":               FlightPathAngle[float64],
		"radius_at_true":                  RadiusAtTrue[float64],
		"speed_at_true":                   SpeedAtTrue[float64],
		"true_at_radius":                  TrueAtRadius[float64],
		"equinoctial_to_state":            EquinoctialToState[float64],
		"state_to_equinoctial":            StateToEquinoctial[float64],
		"classical_to_equinoctial":        ClassicalToEquinoctial[float64],
		"equinoctial_to_classical":        EquinoctialToClassical[float64],
		"mean_longitude_from_true":        MeanLongitudeFromTrue[float64],
		"eccentric_longitude_from_mean":   EccentricLongitudeFromMean[float64],
		"true_longitude_from_mean":        TrueLongitudeFromMean[float64],
		"j2_rates":                        NewJ2Rates[float64],
		"sun_synchronous_inclination":     SunSynchronousInclination[float64],
		"nodal_period":                    NodalPeriod[float64],
		"apsidal_period":                  ApsidalPeriod[float64],
		"sun_synchronous_semi_major_axis": SunSynchronousSemiMajorAxis[float64],
		"eccentric_from_mean":             EccentricFromMean[float64],
		"hyperbolic_from_mean":            HyperbolicFromMean[float64],
		"true_from_parabolic_mean":        TrueFromParabolicMean[float64],
		"parabolic_mean_from_true":        ParabolicMeanFromTrue[float64],
		"true_from_mean":                  TrueFromMean[float64],
		"time_of_flight":                  TimeOfFlight[float64],
		"true_at_time":                    TrueAtTime[float64],
		"lambert":                         NewLambert[float64],
		"lambert_multi":                   LambertMulti[float64],
		"lambert_min_energy":              LambertMinEnergy[float64],
		"lambert_parabolic_time":          LambertParabolicTime[float64],
		"hohmann":                         NewHohmann[float64],
		"bielliptic":                      Bielliptic[float64],
		"plane_change":                    PlaneChange[float64],
		"combined_plane_change":           CombinedPlaneChange[float64],
		"departure_delta_v":               DepartureDeltaV[float64],
		"phasing":                         Phasing[float64],
		"rendezvous_phase_angle":          RendezvousPhaseAngle[float64],
		"universal_anomaly":               UniversalAnomaly[float64],
		"propagate":                       Propagate[float64],
		"propagate_j2_secular":            PropagateJ2Secular[float64],
		"stumpff_c2":                      StumpffC2[float64],
		"stumpff_c3":                      StumpffC3[float64],
		"add":                             Add[float64],
		"sub":                             Sub[float64],
		"scale":                           Scale[float64],
		"dot":                             Dot[float64],
		"cross":                           Cross[float64],
		"norm":                            Norm[float64],
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := rustGoPropagationPorts()
	modules := []string{"anomaly", "classical", "equinoctial", "j2", "kepler", "lambert", "maneuver", "propagate", "stumpff", "vector"}
	pattern := regexp.MustCompile(`(?m)^pub fn (\w+)`)
	count := 0
	for _, module := range modules {
		data, err := fs.ReadFile(os.DirFS("../src"), module+".rs")
		if err != nil {
			t.Fatal(err)
		}
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			if ports[match[1]] == nil {
				t.Errorf("no Go port for %s", match[1])
			}
			delete(ports, match[1])
			count++
		}
	}
	if count != 55 || len(ports) != 0 {
		t.Errorf("expected 55 ports, got %d; unmatched: %v", count, ports)
	}
}

// Given signed zeros and every conic, when dt is zero, then every state bit is preserved.
func TestPropagateZeroPreservesSignedBits(t *testing.T) {
	z := math.Copysign(0, -1)
	for _, v := range [][3]float64{{z, 1, z}, {.3, 1.1, .2}, {0, math.Sqrt2, 0}, {.5, 2, .1}} {
		s := State[float64]{[3]float64{1, z, 0}, v}
		out := propagationAt(t, s, z)
		for i, y := range stateVals(out) {
			if math.Float64bits(y) != math.Float64bits(stateVals(s)[i]) {
				t.Fatal("bits changed")
			}
		}
	}
}

// Given each conic, when propagated, then energy and angular momentum are conserved.
func TestPropagateEnergyAndAngularMomentum(t *testing.T) {
	for _, v := range [][3]float64{{0, 1, 0}, {.3, 1.1, .2}, {0, math.Sqrt2, 0}, {.5, 2, .1}} {
		s := State[float64]{[3]float64{1, 0, 0}, v}
		energy := func(s State[float64]) float64 { return Dot(s.V, s.V)*.5 - 1/Norm(s.R) }
		e0, h0 := energy(s), Cross(s.R, s.V)
		for _, dt := range []float64{.1, 7, -3} {
			got := propagationAt(t, s, dt)
			e1 := energy(got)
			scale := math.Max(math.Abs(e0), math.Abs(e1))
			if diff := math.Abs(e1 - e0); diff > 1e-12*scale && !(diff <= 1e-12 && scale <= 1e-12) {
				t.Errorf("energy v=%v dt=%g: %g versus %g", v, dt, e1, e0)
			}
			h1 := Cross(got.R, got.V)
			for i := range h1 {
				equinoctialClose(t, h1[i], h0[i], 1e-12*math.Max(Norm(h1), Norm(h0)))
			}
		}
	}
}

// Given multiple invalid arguments, when propagated, then validation follows Rust order, even at zero dt.
func TestPropagateRejectedInputs(t *testing.T) {
	nan := math.NaN()
	for _, tc := range []struct {
		s      State[float64]
		dt, mu float64
		name   string
	}{
		{State[float64]{[3]float64{nan, 0, 0}, [3]float64{nan, 0, 0}}, nan, 0, "r"},
		{State[float64]{[3]float64{}, [3]float64{nan, 0, 0}}, nan, 0, "r"},
		{State[float64]{[3]float64{1, 0, 0}, [3]float64{nan, 0, 0}}, nan, 0, "v"},
		{State[float64]{[3]float64{1, 0, 0}, [3]float64{}}, nan, 0, "dt"},
		{State[float64]{[3]float64{1, 0, 0}, [3]float64{}}, 0, 0, "mu"},
	} {
		_, err := Propagate(tc.s, tc.dt, tc.mu)
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != tc.name {
			t.Errorf("want %s, got %v", tc.name, err)
		}
	}
}

// Given wrap boundaries, when secular elements advance by zero, then angles use the Rust ranges and zero bits.
func secularEdges[T Float](t *testing.T) {
	t.Helper()
	c := Classical[T]{P: 2, I: 1, Raan: T(2 * math.Pi), Argp: -T(2 * math.Pi), Nu: -T(math.Pi)}
	got, err := PropagateJ2Secular(c, 0, 1, 0, 1)
	if err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(float64(got.Raan)) != 0 || math.Float64bits(float64(got.Argp)) != 0 || got.Nu != T(math.Pi) {
		t.Errorf("wrap boundaries: %+v", got)
	}
	c.Raan, c.Argp = T(math.Copysign(0, -1)), -epsilon[T]()*epsilon[T]()
	got, err = PropagateJ2Secular(c, 0, 1, 0, 1)
	if err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(float64(got.Raan)) != 0 || math.Float64bits(float64(got.Argp)) != 0 {
		t.Errorf("positive wrap must return positive zero: %+v", got)
	}
}

func TestPropagateJ2SecularEdges(t *testing.T) { secularEdges[float64](t); secularEdges[float32](t) }
