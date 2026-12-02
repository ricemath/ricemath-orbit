package orbit

// Float helpers and input checks, ported from src/float.rs and src/error.rs.
//
// Wrappers that give the same bits as the Rust libm calls, also for float32
// (exact, or correctly rounded in float64 and then in float32): abs, copysign,
// round, sqrt. Every other wrapper (cbrt, hypot, exp, expm1, log, log1p, sin,
// cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, atanh) is another
// algorithm than libm; for float32 it is computed in float64 and rounded once
// to float32. Results agree with the Rust within the fixture tolerances.

import "math"

func is32[T Float]() bool {
	h := 1e-10
	return T(1)+T(h) == T(1)
}

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](math.Ldexp(1, -23))
	}
	return fromF64[T](math.Ldexp(1, -52))
}

func fromF64[T Float](v float64) T { return T(v) }

// fmin returns b when a is NaN, as the Rust trait method does.
func fmin[T Float](a, b T) T {
	if a < b {
		return a
	}
	return b
}

// fmax returns b when a is NaN, as the Rust trait method does.
func fmax[T Float](a, b T) T {
	if a > b {
		return a
	}
	return b
}

func isFinite[T Float](x T) bool {
	f := float64(x)
	return !math.IsNaN(f) && !math.IsInf(f, 0)
}

func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func copysign[T Float](x, s T) T   { return T(math.Copysign(float64(x), float64(s))) }
func round[T Float](x T) T         { return T(math.Round(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T          { return T(math.Cbrt(float64(x))) }
func hypot[T Float](x, y T) T      { return T(math.Hypot(float64(x), float64(y))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }
func expM1[T Float](x T) T         { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T            { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T          { return T(math.Log1p(float64(x))) }
func sin[T Float](x T) T           { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T           { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T           { return T(math.Tan(float64(x))) }
func asin[T Float](x T) T          { return T(math.Asin(float64(x))) }
func acos[T Float](x T) T          { return T(math.Acos(float64(x))) }
func atan[T Float](x T) T          { return T(math.Atan(float64(x))) }
func atan2[T Float](y, x T) T      { return T(math.Atan2(float64(y), float64(x))) }
func sinh[T Float](x T) T          { return T(math.Sinh(float64(x))) }
func cosh[T Float](x T) T          { return T(math.Cosh(float64(x))) }
func tanh[T Float](x T) T          { return T(math.Tanh(float64(x))) }
func asinh[T Float](x T) T         { return T(math.Asinh(float64(x))) }
func atanh[T Float](x T) T         { return T(math.Atanh(float64(x))) }

func invalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

func noValue(reason string) error { return &NoValueError{Reason: reason} }

// checkFinite checks that v is finite (an angle, an anomaly, a time).
func checkFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return invalid(name, "must be finite")
}

// checkEllipticE checks 0 <= e < 1 and finite, name "e".
func checkEllipticE[T Float](e T) error {
	if isFinite(e) && e >= 0 && e < 1 {
		return nil
	}
	return invalid("e", "must be finite, at least 0 and less than 1")
}

// checkHyperbolicE checks e > 1 and finite, name "e".
func checkHyperbolicE[T Float](e T) error {
	if isFinite(e) && e > 1 {
		return nil
	}
	return invalid("e", "must be finite and greater than 1")
}

// value returns v when it is finite, else a NoValueError.
func value[T Float](v T) (T, error) {
	if isFinite(v) {
		return v, nil
	}
	return 0, noValue("the result is not a finite value of the type")
}
