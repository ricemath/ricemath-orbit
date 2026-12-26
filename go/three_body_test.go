package orbit

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func sampleCovariance() Matrix6[float64] {
	var p Matrix6[float64]
	for i, d := range []float64{1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12} {
		p[i][i] = d
	}
	p[0][3], p[3][0] = 3e-10, 3e-10
	p[1][4], p[4][1] = -5e-10, -5e-10
	return p
}

func TestThreeBodyOracleReplay(t *testing.T) {
	lines := strings.Split(string(repoFile(t, "tests/data/three_body.tsv")), "\n")
	rows := 0
	header := true
	for _, line := range lines {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		if header {
			header = false
			continue
		}
		f := strings.Split(line, "\t")
		var a []float64
		for _, s := range f[2:10] {
			if v, err := strconv.ParseFloat(s, 64); err == nil {
				a = append(a, v)
			}
		}
		for len(a) < 8 {
			a = append(a, 0)
		}
		oracle, e1 := strconv.ParseFloat(f[10], 64)
		scale, e2 := strconv.ParseFloat(f[11], 64)
		if e1 != nil || e2 != nil {
			t.Fatalf("bad oracle field in %v", f)
		}
		state := State[float64]{R: [3]float64{a[0], a[1], a[2]}, V: [3]float64{a[3], a[4], a[5]}}
		got, bound, err := threeBodyRowA(f, a, state, oracle, scale)
		if errors.Is(err, errNotMine) {
			got, bound, err = threeBodyRowB(f, a, state, oracle, scale)
		}
		if errors.Is(err, errNotMine) {
			t.Fatalf("unknown function %s", f[0])
		}
		if err != nil {
			t.Fatalf("%s %s: %v", f[0], f[1], err)
		}
		if ratio := math.Abs(got-oracle) / (0x1p-52 * bound); ratio > 64 {
			t.Fatalf("%s %s got %v oracle %v ratio %v", f[0], f[1], got, oracle, ratio)
		}
		rows++
	}
	if rows <= 500 {
		t.Fatalf("only %d rows", rows)
	}
}

func TestThreeBodyInvalidInputs(t *testing.T) {
	s := State[float64]{R: [3]float64{1, 0, 0}, V: [3]float64{0, 1, 0}}
	if _, err := NewLagrangePoints(0.6); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("m 0.6: %v", err)
	}
	if _, err := Cr3bpMassRatio(1.0, 2.0); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("m2 > m1: %v", err)
	}
	if _, err := JacobiConstant([3]float64{-0.01, 0, 0}, [3]float64{}, 0.01); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("at body: %v", err)
	}
	if _, err := StateTransitionMatrix(State[float64]{V: s.V}, 1, 1); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("zero r: %v", err)
	}
	neg := sampleCovariance()
	neg[0][0] = -1
	if _, err := PropagateCovariance(s, neg, 1, 1); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("negative diagonal: %v", err)
	}
	if _, err := Cr3bpToSI(s, 0, 1); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("a = 0: %v", err)
	}
}

func TestThreeBodyCheckValues(t *testing.T) {
	p, err := NewLagrangePoints(0.01215058560962404)
	if err != nil {
		t.Fatal(err)
	}
	for _, c := range [][2]float64{{p.L1[0], 0.836915125772357}, {p.L2[0], 1.15568216544488}} {
		if math.Abs(c[0]-c[1]) > 1e-11 {
			t.Fatalf("got %v want %v", c[0], c[1])
		}
	}
	// Float32 runs through the same code.
	if _, err := NewLagrangePoints(float32(0.01)); err != nil {
		t.Fatal(err)
	}
}

var errNotMine = errors.New("not handled here")

func threeBodyRowA(f []string, a []float64, state State[float64], oracle, scale float64) (got, bound float64, err error) {
	idx := func(i int) int { return int(f[1][i] - '0') }
	unit := math.Max(math.Abs(oracle), 1)
	_, _ = unit, scale
	switch f[0] {
	case "lagrange_points":
		var p LagrangePoints[float64]
		p, err = NewLagrangePoints(a[0])
		got, bound = [5][3]float64{p.L1, p.L2, p.L3, p.L4, p.L5}[idx(1)-1][0], unit
	case "jacobi_constant":
		if f[1][0] == 'L' {
			var p LagrangePoints[float64]
			p, err = NewLagrangePoints(a[0])
			if err == nil {
				got, err = JacobiConstant([5][3]float64{p.L1, p.L2, p.L3, p.L4, p.L5}[idx(1)-1], [3]float64{}, a[0])
			}
		} else {
			got, err = JacobiConstant([3]float64{a[0], a[1], a[2]}, [3]float64{a[3], a[4], a[5]}, a[6])
		}
		bound = unit
	case "cr3bp_acceleration":
		var acc [3]float64
		acc, err = Cr3bpAcceleration([3]float64{a[0], a[1], a[2]}, [3]float64{a[3], a[4], a[5]}, a[6])
		got, bound = acc[idx(0)], unit
	case "state_transition_matrix":
		var m Matrix6[float64]
		m, err = StateTransitionMatrix(state, a[6], a[7])
		got, bound = m[idx(0)][idx(1)], scale
	default:
		err = errNotMine
	}
	return got, bound, err
}

func threeBodyRowB(f []string, a []float64, state State[float64], oracle, scale float64) (got, bound float64, err error) {
	idx := func(i int) int { return int(f[1][i] - '0') }
	unit := math.Max(math.Abs(oracle), 1)
	_, _ = unit, scale
	switch f[0] {
	case "cr3bp_mass_ratio":
		got, err = Cr3bpMassRatio(a[0], a[1])
		bound = math.Abs(oracle)
	case "cr3bp_angular_rate":
		got, err = Cr3bpAngularRate(a[0], a[1])
		bound = math.Abs(oracle)
	case "cr3bp_to_si", "cr3bp_from_si":
		var o State[float64]
		if f[0] == "cr3bp_to_si" {
			o, err = Cr3bpToSI(state, a[6], a[7])
		} else {
			o, err = Cr3bpFromSI(state, a[6], a[7])
		}
		got, bound = [6]float64{o.R[0], o.R[1], o.R[2], o.V[0], o.V[1], o.V[2]}[idx(0)], math.Abs(oracle)
	case "cr3bp_time_to_si":
		got, err = Cr3bpTimeToSI(a[0], a[1])
		bound = math.Abs(oracle)
	case "cr3bp_time_from_si":
		got, err = Cr3bpTimeFromSI(a[0], a[1])
		bound = math.Abs(oracle)
	case "propagate_covariance", "propagate_covariance_with_noise":
		p := sampleCovariance()
		var c Matrix6[float64]
		if f[0] == "propagate_covariance" {
			c, err = PropagateCovariance(state, p, a[6], a[7])
		} else {
			c, err = PropagateCovarianceWithNoise(state, p, p, a[6], a[7])
		}
		got, bound = c[idx(0)][idx(1)], scale
	default:
		err = errNotMine
	}
	return got, bound, err
}
