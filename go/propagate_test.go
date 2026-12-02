package orbit

import (
	"errors"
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
	energy := func(s State[float64]) float64 { return Dot(s.V, s.V)*.5 - 1/Norm(s.R) }
	for _, v := range [][3]float64{{0, 1, 0}, {.3, 1.1, .2}, {0, math.Sqrt2, 0}, {.5, 2, .1}} {
		s := State[float64]{[3]float64{1, 0, 0}, v}
		for _, tc := range []struct {
			name      string
			got, want State[float64]
			tol       float64
		}{
			{"forward_then_back", propagationAt(t, propagationAt(t, s, 2.5), -2.5), s, 1e-12},
			{"time_adds", propagationAt(t, propagationAt(t, s, 1.5), 2), propagationAt(t, s, 3.5), 1e-11},
		} {
			t.Run(tc.name, func(t *testing.T) {
				for i, y := range stateVals(tc.got) {
					equinoctialClose(t, y, stateVals(tc.want)[i], tc.tol)
				}
			})
		}
		t.Run("energy_and_angular_momentum", func(t *testing.T) {
			e0, h0 := energy(s), Cross(s.R, s.V)
			for _, dt := range []float64{.1, 7, -3} {
				got := propagationAt(t, s, dt)
				e := energy(got)
				scale, diff := math.Max(math.Abs(e), math.Abs(e0)), math.Abs(e-e0)
				if !(diff <= 1e-12*scale || (diff <= 1e-12 && scale <= 1e-12)) {
					t.Fatal("energy", v, dt)
				}
				h := Cross(got.R, got.V)
				for i, y := range h {
					equinoctialClose(t, y, h0[i], 1e-12*math.Max(Norm(h), Norm(h0)))
				}
			}
		})
	}
}

// Given invalid inputs, when checked, then errors.As exposes the first Rust input name.
func TestUniversalAnomalyRejectedInputs(t *testing.T) {
	nan := math.NaN()
	for _, tc := range []struct {
		a    [5]float64
		name string
	}{
		{[5]float64{0, nan, nan, nan, 0}, "r0"},
		{[5]float64{1, nan, nan, nan, 0}, "rv0"},
		{[5]float64{1, 0, nan, nan, 0}, "alpha"},
		{[5]float64{1, 0, 1, nan, 0}, "dt"},
		{[5]float64{1, 0, 1, 1, 0}, "mu"},
	} {
		a := tc.a
		_, err := UniversalAnomaly(a[0], a[1], a[2], a[3], a[4])
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != tc.name {
			t.Fatalf("%s: %v", tc.name, err)
		}
	}
	_, err := Propagate(State[float64]{V: [3]float64{0, 1, 0}}, 1, 1)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "r" {
		t.Fatal(err)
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
	seen := map[string]bool{}
	for _, module := range modules {
		data, err := os.ReadFile("../src/" + module + ".rs")
		if err != nil {
			t.Fatal(err)
		}
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			if _, ok := ports[name]; !ok {
				t.Errorf("no Go port for %s", name)
			}
			seen[name] = true
		}
	}
	for name, fn := range ports {
		if !seen[name] || fn == nil {
			t.Errorf("unexpected or nil Go port %s", name)
		}
	}
	if len(seen) != 55 {
		t.Errorf("expected 55 functions, got %d", len(seen))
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
