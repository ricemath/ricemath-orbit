package orbit

import (
	"errors"
	"math"
	"testing"
)

func stumpffReplay[T Float](t *testing.T) {
	t.Helper()
	counts := make([][2]int, 0, 2)
	for _, f := range []struct {
		name string
		call func(T) (T, error)
	}{{"stumpff_c2", StumpffC2[T]}, {"stumpff_c3", StumpffC3[T]}} {
		r := replay(t, f.name, func(_, _ string, a []T) (T, error) { return f.call(a[0]) })
		counts = append(counts, [2]int{r.rows, r.errorRows})
	}
	want := [][2]int{{40, 6}, {40, 5}}
	if is32[T]() {
		want = [][2]int{{41, 12}, {41, 10}}
	}
	checkCounts(t, counts, want)
}
func TestStumpffReplay(t *testing.T) { stumpffReplay[float64](t); stumpffReplay[float32](t) }
func TestStumpffProperties(t *testing.T) {
	for _, psi := range []float64{-30, -2, -1, -.2, 1e-9, .2, 1, 2, 7, 9.8} {
		a, e := StumpffC2(4 * psi)
		b, f := StumpffC3(psi)
		c := 1 - psi*b
		if e != nil || f != nil || math.Abs(2*a-c*c) > 64*epsilon[float64]()*math.Max(c*c, 1) {
			t.Fatal(psi, a, b, e, f)
		}
	}
	last2, last3 := math.Inf(1), math.Inf(1)
	for j := -500; j <= 390; j++ {
		psi := float64(j) * .1
		a, e := StumpffC2(psi)
		b, f := StumpffC3(psi)
		if e != nil || f != nil || a <= 0 || b <= 0 || a > last2 || b > last3 {
			t.Fatal(psi, a, b, e, f)
		}
		last2, last3 = a, b
	}
}

func TestStumpffBranchesJoinAndF32Agrees(t *testing.T) {
	for _, psi := range []float64{1, -1} {
		for _, f := range []func(float64) (float64, error){StumpffC2[float64], StumpffC3[float64]} {
			a, e := f(psi * (1 - epsilon[float64]()))
			b, g := f(psi * (1 + 2*epsilon[float64]()))
			if e != nil || g != nil || math.Abs(a-b) > 8*epsilon[float64]()*a {
				t.Fatal(psi, a, b, e, g)
			}
		}
	}
	for _, psi := range []float32{-50, -1, 0, .5, 3, 30} {
		a, e := StumpffC3(psi)
		b, f := StumpffC3(float64(psi))
		if e != nil || f != nil || math.Abs(float64(a)-b) > 16*float64(epsilon[float32]())*b {
			t.Fatal(psi, a, b, e, f)
		}
	}
}

func TestStumpffZeroSeriesAndOverflow(t *testing.T) {
	for _, f := range []func(float64) (float64, error){StumpffC2[float64], StumpffC3[float64]} {
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err := f(bad)
			var in *InvalidInputError
			if !errors.As(err, &in) || in.Name != "psi" {
				t.Fatal(err)
			}
		}
		if _, err := f(-1e7); !errors.Is(err, ErrNoValue) {
			t.Fatal(err)
		}
	}
	a, e := StumpffC2(0.)
	b, f := StumpffC3(0.)
	c, g := StumpffC2(float32(0))
	d, h := StumpffC3(-715. * 715)
	if e != nil || f != nil || g != nil || h != nil || math.Float64bits(a) != math.Float64bits(.5) || math.Float32bits(c) != math.Float32bits(.5) || math.Abs(b-1./6) > epsilon[float64]()/6 || !isFinite(d) || d <= 1e300 {
		t.Fatal(a, b, c, d, e, f, g, h)
	}
	if _, err := StumpffC3(float32(-1e7)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

func TestStumpffSeriesJoinAndIdentity(t *testing.T) {
	for _, psi := range []float64{1, -1, 9} {
		s := math.Sqrt(math.Abs(psi))
		c2 := (1 - math.Cos(s)) / psi
		c3 := (s - math.Sin(s)) / (psi * s)
		if psi < 0 {
			c2 = (math.Cosh(s) - 1) / -psi
			c3 = (math.Sinh(s) - s) / (-psi * s)
		}
		a, e := StumpffC2(psi)
		b, f := StumpffC3(psi)
		if e != nil || f != nil || math.Abs(a-c2) > 8*epsilon[float64]()*c2 || math.Abs(b-c3) > 16*epsilon[float64]()*c3 {
			t.Fatal(psi, a, b, e, f)
		}
	}
}
