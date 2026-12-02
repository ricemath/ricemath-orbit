package orbit

import "math"

// Anomaly conversions of an ellipse (0 <= e < 1) and a hyperbola (e > 1).
// Angles are radians; hyperbolic anomalies are dimensionless.

// beta returns beta = e/(1+sqrt(1-e^2)) and 1-beta for 0 <= e < 1.
func beta[T Float](e T) (b, oneMinusB T) {
	oneMinusE := 1 - e
	s := sqrt(oneMinusE * (1 + e))
	d := 1 + s
	return e / d, (oneMinusE + s) / d
}

// oddTail returns x - sin x (sign = -1) or sinh x - x (sign = 1) by the series
// sum_{k=1..10} (+-1)^(k+1) x^(2k+1)/(2k+1)!, for |x| <= 1.
func oddTail[T Float](x, sign T) T {
	x2 := sign * x * x
	term := x * x * x / 6
	sum := term
	for k := 2; k <= 10; k++ {
		term = term * x2 / T(2*k*(2*k+1))
		sum += term
	}
	return sum
}

// TrueFromEccentric returns the true anomaly nu of an ellipse:
// nu = E + 2 atan2(beta sin E, (1-beta) + 2 beta sin^2(E/2)), with
// beta = e/(1+sqrt(1-e^2)). eccentricAnomaly is any finite angle in radians;
// e is finite in [0, 1). The result is in radians and keeps the input's turns.
// It returns an InvalidInputError for a non-finite eccentricAnomaly or an
// invalid e, and a NoValueError for a non-finite result.
func TrueFromEccentric[T Float](eccentricAnomaly T, e T) (T, error) {
	if err := checkFinite("eccentric_anomaly", eccentricAnomaly); err != nil {
		return 0, err
	}
	if err := checkEllipticE(e); err != nil {
		return 0, err
	}
	b, oneMinusB := beta(e)
	half := sin(eccentricAnomaly * 0.5)
	den := oneMinusB + T(2*b*half*half)
	return value(eccentricAnomaly + T(2*atan2(T(b*sin(eccentricAnomaly)), den)))
}

// EccentricFromTrue returns the eccentric anomaly E of an ellipse:
// E = nu - 2 atan2(beta sin nu, (1-beta) + 2 beta cos^2(nu/2)). trueAnomaly is
// any finite angle in radians; e is finite in [0, 1). The result is in radians
// and keeps the input's turns. It returns an InvalidInputError for a
// non-finite trueAnomaly or an invalid e, and a NoValueError for a non-finite
// result.
func EccentricFromTrue[T Float](trueAnomaly T, e T) (T, error) {
	if err := checkFinite("true_anomaly", trueAnomaly); err != nil {
		return 0, err
	}
	if err := checkEllipticE(e); err != nil {
		return 0, err
	}
	b, oneMinusB := beta(e)
	half := cos(trueAnomaly * 0.5)
	den := oneMinusB + T(2*b*half*half)
	return value(trueAnomaly - T(2*atan2(T(b*sin(trueAnomaly)), den)))
}

// MeanFromEccentric returns the mean anomaly M = E - e sin E of an ellipse
// (for |E| <= 1: M = (1-e) E + e (E - sin E) by a series, which keeps the
// relative accuracy near e = 1). eccentricAnomaly is any finite angle in
// radians; e is finite in [0, 1). The result is in radians without turn
// reduction. It returns an InvalidInputError for a non-finite
// eccentricAnomaly or an invalid e, and a NoValueError for a non-finite
// result.
func MeanFromEccentric[T Float](eccentricAnomaly T, e T) (T, error) {
	if err := checkFinite("eccentric_anomaly", eccentricAnomaly); err != nil {
		return 0, err
	}
	if err := checkEllipticE(e); err != nil {
		return 0, err
	}
	bigE := eccentricAnomaly
	if abs(bigE) <= 1 {
		return value(T((1-e)*bigE) + T(e*oddTail(bigE, -1)))
	}
	return value(bigE - T(e*sin(bigE)))
}

// TrueFromHyperbolic returns the true anomaly of a hyperbola:
// nu = 2 atan2(sqrt(e+1) tanh(H/2), sqrt(e-1)). hyperbolicAnomaly is any
// finite dimensionless H; e is finite and greater than 1. The result is in
// radians between the asymptotes. It returns an InvalidInputError for a
// non-finite hyperbolicAnomaly or an invalid e, and a NoValueError for a
// non-finite result.
func TrueFromHyperbolic[T Float](hyperbolicAnomaly T, e T) (T, error) {
	if err := checkFinite("hyperbolic_anomaly", hyperbolicAnomaly); err != nil {
		return 0, err
	}
	if err := checkHyperbolicE(e); err != nil {
		return 0, err
	}
	y := sqrt(e+1) * tanh(hyperbolicAnomaly*0.5)
	return value(2 * atan2(y, sqrt(e-1)))
}

// HyperbolicFromTrue returns the hyperbolic anomaly H = 2 atanh(x) with
// x = sqrt(e-1) tan(nu/2)/sqrt(e+1). trueAnomaly is finite, in radians and
// strictly between the asymptotes; e is finite and greater than 1. The result
// is dimensionless. It returns an InvalidInputError for a non-finite
// trueAnomaly or an invalid e, and a NoValueError when |trueAnomaly| >= pi,
// when |x| >= 1 (at or beyond an asymptote) or when the result is non-finite.
func HyperbolicFromTrue[T Float](trueAnomaly T, e T) (T, error) {
	if err := checkFinite("true_anomaly", trueAnomaly); err != nil {
		return 0, err
	}
	if err := checkHyperbolicE(e); err != nil {
		return 0, err
	}
	if abs(trueAnomaly) >= fromF64[T](math.Pi) {
		return 0, noValue("the true anomaly is at or beyond an asymptote")
	}
	x := sqrt(e-1) * tan(trueAnomaly*0.5) / sqrt(e+1)
	if abs(x) >= 1 {
		return 0, noValue("the true anomaly is at or beyond an asymptote")
	}
	return value(2 * atanh(x))
}

// MeanFromHyperbolic returns the mean anomaly M = e sinh H - H of a hyperbola
// (for |H| <= 1: M = (e-1) H + e (sinh H - H) by a series). hyperbolicAnomaly
// is any finite dimensionless H; e is finite and greater than 1. The result is
// dimensionless. It returns an InvalidInputError for a non-finite
// hyperbolicAnomaly or an invalid e, and a NoValueError for a non-finite
// result, including overflow of sinh H.
func MeanFromHyperbolic[T Float](hyperbolicAnomaly T, e T) (T, error) {
	if err := checkFinite("hyperbolic_anomaly", hyperbolicAnomaly); err != nil {
		return 0, err
	}
	if err := checkHyperbolicE(e); err != nil {
		return 0, err
	}
	h := hyperbolicAnomaly
	if abs(h) <= 1 {
		return value(T((e-1)*h) + T(e*oddTail(h, 1)))
	}
	return value(T(e*sinh(h)) - h)
}
