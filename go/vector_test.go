package orbit

import (
	"math"
	"testing"
)

func vectorArithmetic[T Float](t *testing.T) {
	t.Helper()
	a, b := [3]T{1, 2, 3}, [3]T{4, -5, 6}
	for _, v := range []struct{ got, want [3]T }{{Add(a, b), [3]T{5, -3, 9}}, {Sub(a, b), [3]T{-3, 7, -3}}, {Scale(2, a), [3]T{2, 4, 6}}, {Cross(a, b), [3]T{27, 6, -13}}, {Cross([3]T{1, 0, 0}, [3]T{0, 1, 0}), [3]T{0, 0, 1}}} {
		if v.got != v.want {
			t.Fatal(v)
		}
	}
	if Dot(a, b) != 12 {
		t.Fatal("dot product")
	}
}

func TestAddSubScaleDotCrossArithmetic(t *testing.T) {
	vectorArithmetic[float64](t)
	vectorArithmetic[float32](t)
}

func TestNormScales(t *testing.T) {
	if math.Float64bits(Norm([3]float64{3, 4, 12})) != math.Float64bits(13) || math.Float32bits(Norm([3]float32{})) != 0 {
		t.Fatal("exact norms")
	}
	big, small := Norm([3]float64{3e300, 4e300, 0}), Norm([3]float32{3e-30, 0, 4e-30})
	if math.Abs(big-5e300) > 4*epsilon[float64]()*5e300 || abs(small-5e-30) > 4*epsilon[float32]()*5e-30 {
		t.Fatal(big, small)
	}
	if !math.IsNaN(Norm([3]float64{math.NaN(), 1, math.Inf(1)})) || !math.IsInf(Norm([3]float64{1, math.Inf(-1), 0}), 1) {
		t.Fatal("nonfinite norm")
	}
}
