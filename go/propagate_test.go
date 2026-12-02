package orbit

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"regexp"
	"strconv"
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
		return propagationPart(s, field)
	})
	if chi.rows != 38 || chi.errorRows != 17 || prop.rows != 152 || prop.errorRows != 26 {
		t.Fatalf("unexpected reports: %+v %+v", chi, prop)
	}
}

func propagationPart[T Float](s State[T], field string) (T, error) {
	switch field {
	case "r_x":
		return s.R[0], nil
	case "r_y":
		return s.R[1], nil
	case "r_z":
		return s.R[2], nil
	case "v_x":
		return s.V[0], nil
	case "v_y":
		return s.V[1], nil
	case "v_z":
		return s.V[2], nil
	default:
		return 0, noValue("field")
	}
}
func TestPropagateReplayF64(t *testing.T) { propagationReplay[float64](t) }
func TestPropagateReplayF32(t *testing.T) { propagationReplay[float32](t) }

func propagationStart(v [3]float64) State[float64] { return State[float64]{[3]float64{1, 0, 0}, v} }
func propagationAt(t *testing.T, s State[float64], dt float64) State[float64] {
	t.Helper()
	got, err := Propagate(s, dt, 1)
	if err != nil {
		t.Fatal(err)
	}
	return got
}

func propagationNear(t *testing.T, got, want State[float64], tol float64) {
	t.Helper()
	for _, pair := range [][2][3]float64{{got.R, want.R}, {got.V, want.V}} {
		for i, y := range pair[0] {
			if math.Abs(y-pair[1][i]) > tol {
				t.Fatalf("got %+v want %+v tolerance %g", got, want, tol)
			}
		}
	}
}

// Given every conic, when time is zero, reversed, or split, then bits and group properties hold.
func TestPropagateProperties(t *testing.T) {
	for _, v := range [][3]float64{{0, 1, 0}, {.3, 1.1, .2}, {0, math.Sqrt2, 0}, {.5, 2, .1}} {
		s := propagationStart(v)
		t.Run("dt_zero_is_the_same_bits", func(t *testing.T) {
			got := propagationAt(t, s, 0)
			for _, pair := range [][2][3]float64{{got.R, s.R}, {got.V, s.V}} {
				for i, y := range pair[0] {
					if math.Float64bits(y) != math.Float64bits(pair[1][i]) {
						t.Fatal("bits changed")
					}
				}
			}
		})
		t.Run("forward_then_back", func(t *testing.T) { propagationNear(t, propagationAt(t, propagationAt(t, s, 2.5), -2.5), s, 1e-12) })
		t.Run("time_adds", func(t *testing.T) {
			propagationNear(t, propagationAt(t, propagationAt(t, s, 1.5), 2), propagationAt(t, s, 3.5), 1e-11)
		})
		t.Run("energy_and_angular_momentum", func(t *testing.T) {
			energy := func(s State[float64]) float64 { return Dot(s.V, s.V)*.5 - 1/Norm(s.R) }
			e0, h0 := energy(s), Cross(s.R, s.V)
			for _, dt := range []float64{.1, 7, -3} {
				got := propagationAt(t, s, dt)
				e := energy(got)
				scale := math.Max(math.Abs(e), math.Abs(e0))
				diff := math.Abs(e - e0)
				if !(diff <= 1e-12*scale || (diff <= 1e-12 && scale <= 1e-12)) {
					t.Fatal("energy", v, dt)
				}
				h := Cross(got.R, got.V)
				tol := 1e-12 * math.Max(Norm(h), Norm(h0))
				for i, y := range h {
					if math.Abs(y-h0[i]) > tol {
						t.Fatal("angular momentum", v, dt)
					}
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

func secularParts[T Float](c Classical[T]) [6]T { return [6]T{c.P, c.E, c.I, c.Raan, c.Argp, c.Nu} }

// Given the J2 oracles, when replayed in both types, then all fields, errors, and angle ranges pass.
func secularReplay[T Float](t *testing.T) {
	t.Helper()
	file := "j2_propagation.tsv"
	bits := 64
	if is32[T]() {
		file = "j2_propagation_f32.tsv"
		bits = 32
	}
	data, err := os.ReadFile("../tests/data/" + file)
	if err != nil {
		t.Fatal(err)
	}
	counts := [6]int{}
	errorRows, xRows := 0, 0
	worst := 0.0
	for _, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(line, "#") || strings.TrimSpace(line) == "" {
			continue
		}
		fields := strings.Fields(line)
		if len(fields) != 17 {
			t.Fatal("malformed row", line)
		}
		var a [10]T
		for i := range a {
			n, e := strconv.ParseFloat(fields[i+2], bits)
			if e != nil {
				t.Fatal(e)
			}
			a[i] = T(n)
		}
		got, e := PropagateJ2Secular(Classical[T]{a[0], a[1], a[2], a[3], a[4], a[5]}, a[6], a[7], a[8], a[9])
		if fields[12] != "-" {
			errorRows++
			var in *InvalidInputError
			if !errors.As(e, &in) || in.Name != fields[12] {
				t.Fatalf("%s: %v", line, e)
			}
			continue
		}
		if e != nil {
			t.Fatalf("%s: %v", line, e)
		}
		index, units := secularCheckOutput(t, got, fields)
		counts[index]++
		worst = math.Max(worst, units)
		xRows++
	}
	if counts != [6]int{30, 30, 30, 30, 30, 30} || errorRows != 41 {
		t.Fatal(counts, errorRows)
	}
	t.Logf("%s: rows %d, error rows %d, x rows %d, worst %.3g", file, 180+errorRows, errorRows, xRows, worst)
}

func secularCheckOutput[T Float](t *testing.T, got Classical[T], fields []string) (int, float64) {
	t.Helper()

	if got.Raan < 0 || got.Raan >= T(2*math.Pi) || got.Argp < 0 || got.Argp >= T(2*math.Pi) || got.Nu <= -T(math.Pi) || got.Nu > T(math.Pi) {
		t.Fatal("angle range", got)
	}
	index := -1
	for i, name := range []string{"p", "e", "i", "raan", "argp", "nu"} {
		if fields[1] == name {
			index = i
		}
	}
	if index < 0 {
		t.Fatal("unknown field", strings.Join(fields, " "))
	}
	var refs [4]float64
	for i := range refs {
		var err error
		refs[i], err = strconv.ParseFloat(fields[13+i], 64)
		if err != nil {
			t.Fatal(err)
		}
	}
	o, scale, k, x := refs[0], refs[1], refs[2], refs[3]
	y := float64(secularParts(got)[index])
	unit := float64(epsilon[T]()) * scale
	if d := math.Abs(y - o); math.IsNaN(d) || d > k*unit {
		t.Fatalf("%s: got %.17g bound %g", strings.Join(fields, " "), y, k*unit)
	}
	worst := 0.0
	if unit > 0 {
		worst = math.Abs(y-o) / unit
	}
	if math.Abs(x-o) > 1e-6*scale || math.Abs(y-x) > k*unit+math.Abs(x-o) {
		t.Fatal("route X", strings.Join(fields, " "))
	}
	return index, worst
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
		data, err := fs.ReadFile(os.DirFS("../src"), module+".rs")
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

func secularAdvanceTest[T Float](t *testing.T, c Classical[T], dt, j2 T) Classical[T] {
	t.Helper()
	got, err := PropagateJ2Secular(c, dt, 1, j2, 1)
	if err != nil {
		t.Fatal(err)
	}
	return got
}

func secularNear[T Float](t *testing.T, got, want T, scale float64) {
	t.Helper()
	if math.Abs(float64(got-want)) > 128*float64(epsilon[T]())*scale {
		t.Fatalf("got %v want %v scale %g", got, want, scale)
	}
}

// Given elliptic elements, when reversed or advanced with zero J2, then secular and Cartesian motion agree.
func secularProperties[T Float](t *testing.T) {
	t.Helper()
	for _, e := range []T{0, .2, .8} {
		c := Classical[T]{2, e, 1, -1, T(2*math.Pi) + 2, .5}
		j := T(.001)
		zero := secularAdvanceTest(t, c, 0, j)
		expected := c
		expected.Raan = T(2*math.Pi) - 1
		expected.Argp = 2
		for i, got := range secularParts(zero) {
			want := secularParts(expected)[i]
			secularNear(t, got, want, 1+math.Abs(float64(want)))
		}
		for _, dt := range []T{-50, -1, .1, 50} {
			a := c.P / ((1 - e) * (1 + e))
			condition := (1 + math.Abs(float64(dt/(a*sqrt(a))))) / math.Pow(1-float64(e), 2)
			for _, j2 := range []T{-j, 0, j} {
				back := secularAdvanceTest(t, secularAdvanceTest(t, c, dt, j2), -dt, j2)
				for i, got := range secularParts(back) {
					d := got - secularParts(zero)[i]
					secularNear(t, atan2(sin(d), cos(d)), 0, condition)
				}
			}
			got, err := ClassicalToState(secularAdvanceTest(t, c, dt, 0), T(1))
			if err != nil {
				t.Fatal(err)
			}
			initial, err := ClassicalToState(c, T(1))
			if err != nil {
				t.Fatal(err)
			}
			want, err := Propagate(initial, dt, 1)
			if err != nil {
				t.Fatal(err)
			}
			scales := [2]float64{float64(a) * (1 + float64(e)), float64((1 + e) / sqrt(c.P))}
			for k, pair := range [][2][3]T{{got.R, want.R}, {got.V, want.V}} {
				for i, y := range pair[0] {
					secularNear(t, y, pair[1][i], condition*scales[k])
				}
			}
		}
	}
	c := Classical[T]{2, 0, 1, T(2 * math.Pi), -T(2 * math.Pi), -T(math.Pi)}
	out := secularAdvanceTest(t, c, 0, 0)
	for _, y := range []T{out.Raan, out.Argp} {
		if math.Float64bits(float64(y)) != math.Float64bits(0) {
			t.Fatal("zero angle bits", out)
		}
	}
	if math.Float64bits(float64(out.Nu)) != math.Float64bits(float64(T(math.Pi))) {
		t.Fatal("pi angle bits", out)
	}
}

func TestPropagateJ2SecularProperties(t *testing.T) {
	secularProperties[float64](t)
	secularProperties[float32](t)
}

func TestPropagateZeroPreservesSignedBits(t *testing.T) {
	negativeZero := math.Copysign(0, -1)
	s := State[float64]{[3]float64{1, negativeZero, 0}, [3]float64{negativeZero, 1, negativeZero}}
	out := propagationAt(t, s, negativeZero)
	for _, pair := range [][2][3]float64{{out.R, s.R}, {out.V, s.V}} {
		for i, y := range pair[0] {
			if math.Float64bits(y) != math.Float64bits(pair[1][i]) {
				t.Fatal("signed bits changed")
			}
		}
	}
}
