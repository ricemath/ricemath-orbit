package orbit

import "testing"

func vectorArithmetic[T Float](t *testing.T) {
	t.Helper()
	a, b := [3]T{1, 2, 3}, [3]T{4, -5, 6}
	if Add(a, b) != [3]T{5, -3, 9} || Sub(a, b) != [3]T{-3, 7, -3} || Scale(2, a) != [3]T{2, 4, 6} || Cross(a, b) != [3]T{27, 6, -13} || Dot(a, b) != 12 || Norm([3]T{3, 4, 12}) != 13 {
		t.Fatal("vector arithmetic")
	}
}

func TestAddSubScaleDotCrossNorm(t *testing.T) {
	vectorArithmetic[float64](t)
	vectorArithmetic[float32](t)
}
