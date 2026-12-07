package orbit

import "testing"

func vectorArithmetic[T Float](t *testing.T) {
	a, b := [3]T{1, 2, 3}, [3]T{4, -5, 6}
	if Add(a, b) != [3]T{5, -3, 9} || Sub(a, b) != [3]T{-3, 7, -3} || Scale(2, a) != [3]T{2, 4, 6} || Cross(a, b) != [3]T{27, 6, -13} || Dot(a, b) != 12 || Norm([3]T{3, 4, 12}) != 13 {
		t.Fatal("vector arithmetic")
	}
}

func TestAddSubScaleDotCrossNorm(t *testing.T) {
	vectorArithmetic[float64](t)
	vectorArithmetic[float32](t)
}

// Given exact integer vectors, when every vector operation replays in both types, then every component has the analytic value.
func vectorReplay[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []T{-16, -1, 0, 1, 16} {
		a, b := [3]T{n, 2 * n, 3 * n}, [3]T{4 * n, -5 * n, 6 * n}
		if Add(a, b) != [3]T{5 * n, -3 * n, 9 * n} || Sub(a, b) != [3]T{-3 * n, 7 * n, -3 * n} || Scale(2, a) != [3]T{2 * n, 4 * n, 6 * n} || Cross(a, b) != [3]T{27 * n * n, 6 * n * n, -13 * n * n} || Dot(a, b) != 12*n*n {
			t.Fatal("vector replay", n)
		}
		magnitude := n
		if n < 0 {
			magnitude = -n
		}
		if Norm([3]T{3 * n, 4 * n, 12 * n}) != 13*magnitude {
			t.Fatal("norm replay", n)
		}
	}
}

func TestVectorReplayBothPrecisions(t *testing.T) {
	vectorReplay[float64](t)
	vectorReplay[float32](t)
}
