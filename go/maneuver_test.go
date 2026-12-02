package orbit

import (
	"errors"
	"math"
	"testing"
)

func pickHohmann[T Float](h Hohmann[T], field string) (T, error) {
	switch field {
	case "dv1":
		return h.Dv1, nil
	case "dv2":
		return h.Dv2, nil
	case "tof":
		return h.Tof, nil
	}
	return 0, noValue("field")
}

func pickBielliptic[T Float](b BiElliptic[T], field string) (T, error) {
	if field == "dv3" {
		return b.Dv3, nil
	}
	return pickHohmann(Hohmann[T]{b.Dv1, b.Dv2, b.Tof}, field)
}

func maneuverReplay[T Float](t *testing.T) {
	t.Helper()
	functions := []struct {
		name       string
		f          replayFunc[T]
		rows, errs int
	}{
		{"hohmann", func(_, f string, a []T) (T, error) {
			h, e := NewHohmann(a[0], a[1], a[2])
			if e != nil {
				return 0, e
			}
			return pickHohmann(h, f)
		}, 39, 12},
		{"bielliptic", func(_, f string, a []T) (T, error) {
			h, e := Bielliptic(a[0], a[1], a[2], a[3])
			if e != nil {
				return 0, e
			}
			return pickBielliptic(h, f)
		}, 46, 18},
		{"plane_change", func(_, _ string, a []T) (T, error) { return PlaneChange(a[0], a[1]) }, 13, 6},
		{"combined_plane_change", func(_, _ string, a []T) (T, error) { return CombinedPlaneChange(a[0], a[1], a[2]) }, 17, 9},
	}
	for i, fn := range functions {
		r := replay(t, fn.name, fn.f)
		n := fn.errs
		if is32[T]() && i >= 2 {
			n++
		}
		checkCounts(t, [][2]int{{r.rows, r.errorRows}}, [][2]int{{fn.rows, n}})
	}
	supplemental[T](t, "phasing", 4, 198, func(n, f string, a []T, revs uint32) (T, error) {
		switch n {
		case "departure_delta_v":
			return DepartureDeltaV(a[0], a[1], a[2])
		case "rendezvous_phase_angle":
			return RendezvousPhaseAngle(a[0], a[1], a[2])
		case "phasing":
			h, e := Phasing(a[0], a[1], revs, a[3])
			if e != nil {
				return 0, e
			}
			return pickHohmann(h, f)
		}
		return 0, noValue("function")
	})
}
func TestNewHohmannReplay(t *testing.T) { maneuverReplay[float64](t); maneuverReplay[float32](t) }
func TestNewHohmannUnknownFieldIsNoValue(t *testing.T) {
	_, e := pickHohmann(Hohmann[float64]{}, "bad")
	_, b := pickBielliptic(BiElliptic[float64]{}, "bad")
	if !errors.Is(e, ErrNoValue) || !errors.Is(b, ErrNoValue) {
		t.Fatal(e, b)
	}
}

func withinTransfer(a, b float64) bool {
	return math.Abs(a-b) <= 1e-14*math.Max(math.Abs(a), math.Abs(b))
}

func TestNewHohmannEqualAndReversedOrbits(t *testing.T) {
	for _, r := range []float64{1, 7, 7000, 42164} {
		for _, mu := range []float64{1, 398600.4418} {
			h, e := NewHohmann(r, r, mu)
			if e != nil || math.Float64bits(math.Abs(h.Dv1)) != 0 || math.Float64bits(math.Abs(h.Dv2)) != 0 {
				t.Fatal(h, e)
			}
		}
	}
	for _, p := range [][2]float64{{1, 1}, {1, 1 + math.Ldexp(1, -30)}, {1, 6.6}, {7000, 42164}, {1.5, 2}} {
		for _, mu := range []float64{1, 398600.4418} {
			a, e := NewHohmann(p[0], p[1], mu)
			b, e2 := NewHohmann(p[1], p[0], mu)
			if e != nil || e2 != nil || !withinTransfer(b.Dv1, -a.Dv2) || !withinTransfer(b.Dv2, -a.Dv1) {
				t.Fatal(a, b, e, e2)
			}
		}
	}
}

func TestBiellipticWithRbAtR2IsHohmann(t *testing.T) {
	for _, p := range [][2]float64{{1, 1}, {1, 6.6}, {7000, 42164}, {1.5, 2}} {
		for _, mu := range []float64{1, 398600.4418} {
			h, e := NewHohmann(p[0], p[1], mu)
			b, e2 := Bielliptic(p[0], p[1], p[1], mu)
			coast := math.Pi * math.Sqrt(p[1]*p[1]*p[1]/mu)
			if e != nil || e2 != nil || !withinTransfer(b.Dv1, h.Dv1) || !withinTransfer(b.Dv2, h.Dv2) || math.Float64bits(math.Abs(b.Dv3)) != 0 || !withinTransfer(b.Tof, h.Tof+coast) {
				t.Fatal(h, b, e, e2)
			}
		}
	}
}

func TestCombinedPlaneChangeBounds(t *testing.T) {
	speeds := []float64{0, .5, 1, 1 + math.Ldexp(1, -30), 2, 7.5, 100, 30000}
	for _, v1 := range speeds {
		for _, v2 := range speeds {
			for _, a := range []float64{0, 1e-9, .1, .5, 1, 2, math.Pi} {
				c, e := CombinedPlaneChange(v1, v2, a)
				p, e2 := PlaneChange(math.Min(v1, v2), a)
				if e != nil || e2 != nil || c > math.Abs(v1-v2)+p*1.0000001 {
					t.Fatal(v1, v2, a, c, p, e, e2)
				}
				if v1 == v2 && math.Abs(c-p) > 4*epsilon[float64]()*math.Max(c, p) {
					t.Fatal(c, p)
				}
			}
		}
	}
}

func TestBiellipticBadInputs(t *testing.T) {
	_, err := Bielliptic(1., .5, 2, 1)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "rb" {
		t.Fatal(err)
	}
	_, err = PlaneChange(1., 4)
	if !errors.As(err, &in) || in.Name != "angle" {
		t.Fatal(err)
	}
	pi := float32(math.Pi)
	_, err = PlaneChange(float32(1), pi)
	if !errors.As(err, &in) || in.Name != "angle" {
		t.Fatal(err)
	}
	if _, err := PlaneChange(float32(1), math.Float32frombits(math.Float32bits(pi)-1)); err != nil {
		t.Fatal(err)
	}
}

func phasingLimits[T Float](t *testing.T) {
	t.Helper()
	r, mu := T(7000), T(60000)
	for _, revs := range []uint32{1, 2, 5} {
		h, e := Phasing(r, 0, revs, mu)
		want := T(revs) * T(2*math.Pi) * r * sqrt(r/mu)
		if e != nil || math.Float64bits(float64(h.Dv1)) != 0 || math.Float64bits(float64(h.Dv2)) != 0 || abs(h.Tof-want) > 32*epsilon[T]()*want {
			t.Fatal(h, e)
		}
	}
	dv, e := DepartureDeltaV(r, 0, mu)
	want := (sqrt(T(2)) - 1) * sqrt(mu/r)
	if e != nil || abs(dv-want) > 32*epsilon[T]()*want {
		t.Fatal(dv, e)
	}
	a, e := RendezvousPhaseAngle(r, r, mu)
	if e != nil || math.Float64bits(float64(abs(a))) != 0 {
		t.Fatal(a, e)
	}
}

func TestDepartureDeltaVPhysicalLimits(t *testing.T) {
	phasingLimits[float64](t)
	phasingLimits[float32](t)
}
