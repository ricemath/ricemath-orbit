package orbit

import "math"

// Delaunay holds actions BigL=sqrt(mu*a), BigG=sqrt(mu*p), BigH=BigG*cos(i) in L²/t, and angles L (mean anomaly), G (periapsis), H (node) in radians. Angles retain turns. The type itself has no checks or errors.
type Delaunay[T Float] struct{ BigL, BigG, BigH, L, G, H T }

func checkConicE[T Float](e T) error {
	return inputError(isFinite(e) && e >= 0, "e", "must be finite and at least 0")
}

func checkClassical[T Float](c Classical[T], mu T, elliptic bool) error {
	echeck := checkConicE(c.E)
	if elliptic {
		echeck = checkEllipticE(c.E)
	}
	return firstError(checkPositive("p", c.P), echeck, checkInclination(c.I), checkFinite("raan", c.Raan), checkFinite("argp", c.Argp), checkFinite("nu", c.Nu), checkPositive("mu", mu))
}

func positiveAngle[T Float](a T) T {
	if a < 0 {
		w := a + T(2*math.Pi)
		if w >= T(2*math.Pi) {
			return 0
		}
		return w
	}
	return a
}
func divideVector[T Float](a [3]T, d T) [3]T { return [3]T{a[0] / d, a[1] / d, a[2] / d} }
func finiteVector[T Float](a [3]T) bool      { return isFinite(a[0]) && isFinite(a[1]) && isFinite(a[2]) }

// ClassicalToState returns r=(p/(1+e*cos(nu)))*rhat and its conic velocity. Position uses L, velocity L/t, mu L³/t², angles radians. InvalidInputError names the first invalid field then mu; NoValueError reports an asymptote or overflow.
func ClassicalToState[T Float](c Classical[T], mu T) (State[T], error) {
	if err := checkClassical(c, mu, false); err != nil {
		return State[T]{}, err
	}
	d := 1 + T(c.E*cos(c.Nu))
	if d <= 0 || (c.E >= 1 && abs(c.Nu) >= T(math.Pi)) {
		return State[T]{}, noValue("no point of the conic at this true anomaly")
	}
	u, err := value(c.Argp + c.Nu)
	if err != nil {
		return State[T]{}, err
	}
	co, so, cu, su, ci, si := cos(c.Raan), sin(c.Raan), cos(u), sin(u), cos(c.I), sin(c.I)
	radial := [3]T{T(co*cu) - T(so*su*ci), T(so*cu) + T(co*su*ci), su * si}
	transverse := [3]T{T(-co*su) - T(so*cu*ci), T(-so*su) + T(co*cu*ci), cu * si}
	k := sqrt(mu / c.P)
	r := Scale(c.P/d, radial)
	v := Add(Scale(k*c.E*sin(c.Nu), radial), Scale(k*d, transverse))
	return State[T]{r, v}, firstError(finiteResults(r[0], r[1], r[2]), finiteResults(v[0], v[1], v[2]))
}

// StateToClassical uses h=r cross v, p=|h|²/mu and the eccentricity vector. Lengths use L, velocities L/t, mu L³/t², angles radians. InvalidInputError checks r, v, then mu; NoValueError reports radial motion or nonfinite results.
func StateToClassical[T Float](s State[T], mu T) (Classical[T], error) {
	r, v := s.R, s.V
	if !finiteVector(r) || r == [3]T{} {
		return Classical[T]{}, invalid("r", "must be finite and not the zero vector")
	}
	if !finiteVector(v) {
		return Classical[T]{}, invalid("v", "must be finite")
	}
	if err := checkPositive("mu", mu); err != nil {
		return Classical[T]{}, err
	}
	h := Cross(r, v)
	hn, err := value(Norm(h))
	if err != nil {
		return Classical[T]{}, err
	}
	if hn == 0 {
		return Classical[T]{}, noValue("a straight-line orbit has no orbital plane")
	}
	p, err := value(T(hn*hn) / mu)
	if err != nil {
		return Classical[T]{}, err
	}
	nn := hypot(h[0], h[1])
	i := clampInclination(atan2(nn, h[2]))
	raan := T(0)
	xhat := [3]T{1, 0, 0}
	if nn > 0 {
		raan = positiveAngle(atan2(h[0], -h[1]))
		xhat = [3]T{-h[1] / nn, h[0] / nn, 0}
	}
	yhat := Cross(divideVector(h, hn), xhat)
	rn := Norm(r)
	ev := Sub(divideVector(Cross(v, h), mu), divideVector(r, rn))
	e := Norm(ev)
	if err := finiteResults(rn, e); err != nil {
		return Classical[T]{}, err
	}
	argp := T(0)
	if e != 0 {
		argp = atan2(Dot(ev, yhat), Dot(ev, xhat))
	}
	u := atan2(Dot(r, yhat), Dot(r, xhat))
	nu := u - argp
	if nu <= -T(math.Pi) {
		nu += T(2 * math.Pi)
	} else if nu > T(math.Pi) {
		nu -= T(2 * math.Pi)
	}
	return Classical[T]{p, e, i, raan, positiveAngle(argp), nu}, finiteResults(i, raan, argp, nu)
}

// ClassicalToDelaunay returns L=sqrt(mu*p)/sqrt(1-e²), G=sqrt(mu*p), H=G*cos(i). Actions use L²/t, mu L³/t², angles radians. InvalidInputError checks elliptic elements in field order then mu; NoValueError reports nonfinite results.
func ClassicalToDelaunay[T Float](c Classical[T], mu T) (Delaunay[T], error) {
	if err := checkClassical(c, mu, true); err != nil {
		return Delaunay[T]{}, err
	}
	g := sqrt(mu) * sqrt(c.P)
	l := g / sqrt((1-c.E)*(1+c.E))
	if err := finiteResults(g, l); err != nil {
		return Delaunay[T]{}, err
	}
	eccentric, err := EccentricFromTrue(c.Nu, c.E)
	if err != nil {
		return Delaunay[T]{}, err
	}
	mean, err := MeanFromEccentric(eccentric, c.E)
	return Delaunay[T]{l, g, g * cos(c.I), mean, c.Argp, c.Raan}, err
}

// DelaunayToClassical returns p=G²/mu, e=sqrt((L-G)/L)*sqrt(1+G/L), inclination from the momentum triangle, and true anomaly from Kepler equation. Actions use L²/t, mu L³/t², angles radians. InvalidInputError checks fields then mu; NoValueError reports an unrepresentable ellipse; NoConvergenceError reports failure of the Kepler solver.
func DelaunayToClassical[T Float](d Delaunay[T], mu T) (Classical[T], error) {
	err := firstError(checkPositive("big_l", d.BigL), inputError(isFinite(d.BigG) && d.BigG > 0 && d.BigG <= d.BigL, "big_g", "must be finite and in (0, L]"), inputError(isFinite(d.BigH) && abs(d.BigH) <= d.BigG, "big_h", "must be finite and in [-G, G]"), checkFinite("l", d.L), checkFinite("g", d.G), checkFinite("h", d.H), checkPositive("mu", mu))
	if err != nil {
		return Classical[T]{}, err
	}
	ratio := d.BigG / d.BigL
	e := sqrt((d.BigL-d.BigG)/d.BigL) * sqrt(1+ratio)
	if e >= 1 {
		return Classical[T]{}, noValue("the eccentricity rounds outside the elliptic domain")
	}
	rootP := d.BigG / sqrt(mu)
	p, err := value(rootP * rootP)
	if err != nil {
		return Classical[T]{}, err
	}
	if p <= 0 {
		return Classical[T]{}, noValue("the semi-latus rectum underflows")
	}
	cosine := d.BigH / d.BigG
	sine := sqrt((d.BigG-abs(d.BigH))/d.BigG) * sqrt(1+abs(cosine))
	nu, err := TrueFromMean(d.L, e)
	return Classical[T]{p, e, clampInclination(atan2(sine, cosine)), d.H, d.G, nu}, err
}

func conicComponents[T Float](e, nu T) (denominator, radialComponent T, err error) {
	d := 1 + T(e*cos(nu))
	if d <= 0 {
		return 0, 0, noValue("no point of the conic at this true anomaly")
	}
	radial := e * sin(nu)
	return d, radial, finiteResults(d, radial)
}

// FlightPathAngle returns atan2(e*sin(nu),1+e*cos(nu)) in radians. Inputs are dimensionless. InvalidInputError checks e then nu; NoValueError reports an asymptote or nonfinite result.
func FlightPathAngle[T Float](e, nu T) (T, error) {
	if err := firstError(checkConicE(e), checkFinite("nu", nu)); err != nil {
		return 0, err
	}
	d, r, err := conicComponents(e, nu)
	return checkedValue(atan2(r, d), err)
}

// RadiusAtTrue returns p/(1+e*cos(nu)) in length units L; nu uses radians. InvalidInputError checks p>0, e>=0, then finite nu; NoValueError reports an asymptote or nonfinite result.
func RadiusAtTrue[T Float](p, e, nu T) (T, error) {
	if err := firstError(checkPositive("p", p), checkConicE(e), checkFinite("nu", nu)); err != nil {
		return 0, err
	}
	d, _, err := conicComponents(e, nu)
	return checkedValue(p/d, err)
}

// SpeedAtTrue returns sqrt(mu/p)*hypot(1+e*cos(nu),e*sin(nu)) in L/t. p uses L, mu L³/t², nu radians. InvalidInputError checks arguments in order; NoValueError reports an asymptote or nonfinite result.
func SpeedAtTrue[T Float](p, e, nu, mu T) (T, error) {
	if err := firstError(checkPositive("p", p), checkConicE(e), checkFinite("nu", nu), checkPositive("mu", mu)); err != nil {
		return 0, err
	}
	d, r, err := conicComponents(e, nu)
	return checkedValue(sqrt(mu/p)*hypot(d, r), err)
}

// TrueAtRadius returns acos((p/r-1)/e) in [0,pi] radians. p and r share unit L. InvalidInputError checks positive p, nonnegative e, then positive r; NoValueError reports a circle, unreachable radius, or nonfinite result.
func TrueAtRadius[T Float](p, e, r T) (T, error) {
	if err := firstError(checkPositive("p", p), checkConicE(e), checkPositive("r", r)); err != nil {
		return 0, err
	}
	if e == 0 {
		return 0, noValue("a circle does not determine a true anomaly from radius")
	}
	cosine, err := value((p/r - 1) / e)
	if err != nil {
		return 0, err
	}
	if abs(cosine) > 1 {
		return 0, noValue("the radius is not reachable on this conic")
	}
	return value(acos(cosine))
}

// clampInclination returns the largest value of T that is not above the real pi
// when x is above it. float32(math.Pi) is 8.74e-8 above real pi; float64 is below it.
func clampInclination[T Float](x T) T {
	for float64(x) > math.Pi {
		x = T(math.Nextafter32(float32(x), 0))
	}
	return x
}
