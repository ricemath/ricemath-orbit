package orbit

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// relativeRow runs one row of tests/data/relative.tsv through the Go function.
func relativeRow(fn, variant string, a []float64) (float64, error) {
	switch fn {
	case "cw_state_transition":
		m, e := CwStateTransition(a[0], a[1])
		return m[variant[0]-'0'][variant[1]-'0'], e
	case "cw_propagate":
		s, e := CwPropagate([3]float64{a[2], a[3], a[4]}, [3]float64{a[5], a[6], a[7]}, a[0], a[1])
		return append(s.R[:], s.V[:]...)[variant[0]-'0'], e
	case "cw_two_impulse":
		d, e := CwTwoImpulse([3]float64{a[2], a[3], a[4]}, [3]float64{a[5], a[6], a[7]}, a[0], a[1])
		return append(d.Dv1[:], d.Dv2[:]...)[(variant[2]-'1')*3+variant[3]-'0'], e
	case "hill_drift_per_orbit":
		return HillDriftPerOrbit(a[0])
	case "hill_drift_rate":
		return HillDriftRate(a[0], a[1])
	case "edelbaum_delta_v":
		return EdelbaumDeltaV(a[0], a[1], a[2])
	case "edelbaum_start_yaw":
		return EdelbaumStartYaw(a[0], a[1], a[2])
	case "constant_acceleration_time":
		return ConstantAccelerationTime(a[0], a[1])
	case "oberth_excess_speed":
		return OberthExcessSpeed(a[0], a[1], a[2], a[3])
	case "ground_track_shift":
		return GroundTrackShift(a[0], a[1])
	case "repeat_ground_track_semi_major_axis":
		return RepeatGroundTrackSemiMajorAxis(uint32(a[0]), uint32(a[1]), a[2], a[3])
	}
	panic("unknown function " + fn)
}

// Given the rows of tests/data/relative.tsv, when each function runs, then the value is within k*eps*scale of the oracle and error rows give the named error.
func TestRelativeAndLowThrustReplay(t *testing.T) {
	data := repoFile(t, "tests/data/relative.tsv")
	counts := map[string]int{}
	for _, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(line, "#") || strings.TrimSpace(line) == "" || strings.HasPrefix(line, "function") {
			continue
		}
		f := strings.Split(line, "\t")
		if len(f) != 14 {
			t.Fatalf("malformed row: %s", line)
		}
		var args []float64
		for _, x := range f[2:10] {
			if v, err := strconv.ParseFloat(x, 64); err == nil {
				args = append(args, v)
			}
		}
		got, err := relativeRow(f[0], f[1], args)
		counts[f[0]]++
		var in *InvalidInputError
		switch f[10] {
		case "-":
			o, e1 := strconv.ParseFloat(f[11], 64)
			scale, e2 := strconv.ParseFloat(f[12], 64)
			k, e3 := strconv.ParseFloat(f[13], 64)
			if e1 != nil || e2 != nil || e3 != nil {
				t.Fatalf("%s: bad oracle field", line)
			}
			if err != nil || math.Abs(got-o) > k*0x1p-52*scale {
				t.Errorf("%s: got %v (%v), oracle %v", line, got, err, o)
			}
		case "!":
			if !errors.Is(err, ErrNoValue) {
				t.Errorf("%s: want NoValue, got %v", line, err)
			}
		default:
			if !errors.As(err, &in) || in.Name != f[10] {
				t.Errorf("%s: want InvalidInput %s, got %v", line, f[10], err)
			}
		}
	}
	if len(counts) != 11 {
		t.Errorf("functions with rows: %d, want 11", len(counts))
	}
}

// Given the check values of the Rust tests, when the Go functions run, then they agree.
func TestRelativeCheckValues(t *testing.T) {
	s, err := CwPropagate([3]float64{100, -250, 40}, [3]float64{.2, -.1, .05}, .00113, 1700)
	want := [3]float64{431.46014095872, -1136.9446519209, 27.838508181995}
	for i := range want {
		if err != nil || math.Abs(s.R[i]-want[i]) > 1e-9*math.Max(1, math.Abs(want[i])) {
			t.Fatal(s, err)
		}
	}
	dv, err := EdelbaumDeltaV(7.726, 3.0747, 28.5*math.Pi/180)
	if err != nil || math.Abs(dv-5.95097410826) > 1e-10 {
		t.Fatal(dv, err)
	}
	if _, err := CwTwoImpulse([3]float64{1, 0, 0}, [3]float64{}, 1, math.Pi); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	if _, err := HillDriftRate(0.0, 1.0); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if v, err := HillDriftPerOrbit(float32(1)); err != nil || math.Abs(float64(v)+3*math.Pi) > 1e-6 {
		t.Fatal(v, err)
	}
}

// Given the fresh rows of entry [1][0] with n t below 1e-2, when CwStateTransition runs, then each value is within k*eps*scale of the oracle.
func TestCwTransitionSmallAngle(t *testing.T) {
	count := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/sverif/generated/fresh_points.tsv")), "\n") {
		f := strings.Split(line, "\t")
		if len(f) != 18 || f[0] != "cw_state_transition" || f[1] != "10" {
			continue
		}
		n, e1 := strconv.ParseFloat(f[2], 64)
		tt, e2 := strconv.ParseFloat(f[3], 64)
		o, e3 := strconv.ParseFloat(f[12], 64)
		scale, e4 := strconv.ParseFloat(f[13], 64)
		k, e5 := strconv.ParseFloat(f[16], 64)
		if e1 != nil || e2 != nil || e3 != nil || e4 != nil || e5 != nil || n*tt >= 1e-2 {
			continue
		}
		count++
		m, err := CwStateTransition(n, tt)
		if got := m[1][0]; err != nil || math.Abs(got-o) > k*0x1p-52*scale {
			t.Errorf("%s: got %v (%v), oracle %v", line, got, err, o)
		}
	}
	if count < 1 {
		t.Fatalf("no small-angle rows")
	}
}
