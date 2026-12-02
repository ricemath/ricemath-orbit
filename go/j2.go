package orbit

import "math"

func inputError(ok bool, name, reason string) error {
	if ok {
		return nil
	}
	return invalid(name, reason)
}
func checkPositive[T Float](name string, v T) error {
	return inputError(isFinite(v) && v > 0, name, "must be finite and greater than 0")
}

func checkInclination[T Float](i T) error {
	return inputError(isFinite(i) && i >= 0 && float64(i) <= math.Pi, "i", "must be finite and in [0, pi]")
}
func checkedValue[T Float](v T, err error) (T, error) {
	if err != nil {
		return 0, err
	}
	return value(v)
}
func j2Factors[T Float](a, e, mu, j2, rEq T) (T, T, T) {
	n := sqrt(mu/a) / a
	gap, sum := 1-e, 1+e
	p := a * gap * sum
	q := rEq / p
	return n, 3 * n * j2 * q * q / 2, sqrt(gap * sum)
}

// firstError preserves the argument priority of pure input checks.
func firstError(checks ...error) error {
	for _, err := range checks {
		if err != nil {
			return err
		}
	}
	return nil
}

func checkJ2[T Float](a, e, third, mu, j2, rEq T, name string) error {
	thirdError := checkFinite(name, third)
	if name == "i" {
		thirdError = checkInclination(third)
	}
	return firstError(checkPositive("a", a), checkEllipticE(e), thirdError, checkPositive("mu", mu), checkFinite("j2", j2), checkPositive("r_eq", rEq))
}

func finiteResults[T Float](vs ...T) error {
	for _, v := range vs {
		if _, err := value(v); err != nil {
			return err
		}
	}
	return nil
}

// NewJ2Rates returns (-K cos i, K(5 cos²i-1)/2, n+K eta(3 cos²i-1)/2)
// in radians/t, with n=sqrt(mu/a)/a, eta=sqrt(1-e²), K=3 n j2 (rEq/p)²/2.
// Lengths use L and mu uses L³/t². InvalidInputError names the first invalid
// argument; NoValueError reports a nonfinite rate.
func NewJ2Rates[T Float](a T, e T, i T, mu T, j2 T, rEq T) (J2Rates[T], error) {
	var r J2Rates[T]
	if err := checkJ2(a, e, i, mu, j2, rEq, "i"); err != nil {
		return r, err
	}
	n, k, eta := j2Factors(a, e, mu, j2, rEq)
	c := cos(i)
	c2 := c * c
	r = J2Rates[T]{-k * c, k * (T(5*c2) - 1) / 2, n + T(k*eta*(T(3*c2)-1)/2)}
	return r, finiteResults(r.RaanDot, r.ArgpDot, r.MeanAnomalyDot)
}

// SunSynchronousInclination returns acos(-raanDot/K) in radians, using the
// NewJ2Rates factor K and units. InvalidInputError names invalid arguments;
// NoValueError reports zero K, an unattainable rate, or a nonfinite result.
func SunSynchronousInclination[T Float](a T, e T, raanDot T, mu T, j2 T, rEq T) (T, error) {
	if err := checkJ2(a, e, raanDot, mu, j2, rEq, "raan_dot"); err != nil {
		return 0, err
	}
	_, k, _ := j2Factors(a, e, mu, j2, rEq)
	if k == 0 {
		return 0, noValue("K is zero")
	}
	c := -raanDot / k
	if abs(c) > 1 {
		return 0, noValue("no inclination has this nodal rate")
	}
	return value(acos(c))
}

// NodalPeriod returns 2 pi/(meanAnomalyDot+argpDot) in t, with NewJ2Rates
// units and InvalidInputError checks. NoValueError reports a nonpositive
// argument-of-latitude rate or a nonfinite result.
func NodalPeriod[T Float](a T, e T, i T, mu T, j2 T, rEq T) (T, error) {
	r, err := NewJ2Rates(a, e, i, mu, j2, rEq)
	return ratePeriod(r.MeanAnomalyDot+r.ArgpDot, err, "the rate of the argument of latitude is not positive")
}

// ApsidalPeriod returns 2 pi/|argpDot| in t, with NewJ2Rates units and
// InvalidInputError checks. NoValueError reports zero rotation or a nonfinite result.
func ApsidalPeriod[T Float](a T, e T, i T, mu T, j2 T, rEq T) (T, error) {
	r, err := NewJ2Rates(a, e, i, mu, j2, rEq)
	return ratePeriod(abs(r.ArgpDot), err, "the periapsis does not turn")
}

// SunSynchronousSemiMajorAxis returns (-3 sqrt(mu) j2 rEq² cos(i)/
// (2 (1-e²)² raanDot))^(2/7) in L; rates use radians/t and mu uses L³/t².
// InvalidInputError names the first invalid argument; NoValueError reports
// zero raanDot, a nonpositive power base, or a nonfinite result.
func SunSynchronousSemiMajorAxis[T Float](e T, i T, raanDot T, mu T, j2 T, rEq T) (T, error) {
	if err := firstError(checkEllipticE(e), checkInclination(i), checkFinite("raan_dot", raanDot), checkPositive("mu", mu), checkFinite("j2", j2), checkPositive("r_eq", rEq)); err != nil {
		return 0, err
	}
	if raanDot == 0 {
		return 0, noValue("raan_dot is zero")
	}
	eta2 := (1 - e) * (1 + e)
	top := -3 * sqrt(mu) * j2 * rEq * rEq * cos(i) / 2
	base, err := value(top / (eta2 * eta2 * raanDot))
	if err != nil {
		return 0, err
	}
	if base > 0 {
		return value(exp(ln(base) * 2 / 7))
	}
	return 0, noValue("no axis has this nodal rate")
}

func ratePeriod[T Float](rate T, err error, reason string) (T, error) {
	if err != nil {
		return 0, err
	}
	if rate <= 0 {
		return 0, noValue(reason)
	}
	return value(T(2*math.Pi) / rate)
}
