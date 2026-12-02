package orbit

import "math"

// Add returns a+b componentwise, in the common input unit. No checks or errors.
func Add[T Float](a, b [3]T) [3]T { return [3]T{a[0] + b[0], a[1] + b[1], a[2] + b[2]} }

// Sub returns a-b componentwise, in the common input unit. No checks or errors.
func Sub[T Float](a, b [3]T) [3]T { return [3]T{a[0] - b[0], a[1] - b[1], a[2] - b[2]} }

// Scale returns s*a, in the product of the input units. No checks or errors.
func Scale[T Float](s T, a [3]T) [3]T { return [3]T{s * a[0], s * a[1], s * a[2]} }

// Dot returns ax*bx+ay*by+az*bz in that order, in the product of input units.
// No checks or errors; arithmetic may overflow.
func Dot[T Float](a, b [3]T) T { return T(T(a[0]*b[0])+T(a[1]*b[1])) + T(a[2]*b[2]) }

// Cross returns a cross b, in the product of input units. No checks or errors.
func Cross[T Float](a, b [3]T) [3]T {
	return [3]T{T(a[1]*b[2]) - T(a[2]*b[1]), T(a[2]*b[0]) - T(a[0]*b[2]), T(a[0]*b[1]) - T(a[1]*b[0])}
}

// Norm returns sqrt(ax²+ay²+az²), scaled against overflow, in the input unit.
// No errors; any NaN component returns NaN, otherwise infinity returns infinity.
func Norm[T Float](a [3]T) T {
	m := fmax(fmax(abs(a[0]), abs(a[1])), abs(a[2]))
	for _, x := range a {
		if math.IsNaN(float64(x)) {
			return T(math.NaN())
		}
	}
	if m == 0 || !isFinite(m) {
		return m
	}
	x, y, z := a[0]/m, a[1]/m, a[2]/m
	return m * sqrt(T(T(x*x)+T(y*y))+T(z*z))
}
