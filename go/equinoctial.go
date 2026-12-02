package orbit

import "math"

func checkEquinoctial[T Float](q Equinoctial[T]) error {
	return firstError(checkPositive("p", q.P), checkFinite("f", q.F), checkFinite("g", q.G), checkFinite("h", q.H), checkFinite("k", q.K), checkFinite("l", q.L))
}

func checkedEquinoctial[T Float](q Equinoctial[T]) (Equinoctial[T], error) {
	if err := finiteResults(q.P, q.F, q.G, q.H, q.K, q.L); err != nil {
		return Equinoctial[T]{}, err
	}
	return q, nil
}

func equinoctialFrame[T Float](h, k T) (fhat, ghat [3]T) {
	inverse := 1 / (T(1+T(h*h)) + T(k*k))
	fhat = [3]T{T(1-T(k*k)) + T(h*h), 2 * h * k, -2 * k}
	ghat = [3]T{2 * h * k, T(1+T(k*k)) - T(h*h), 2 * h}
	return Scale(inverse, fhat), Scale(inverse, ghat)
}

func wrapPositive[T Float](x T) T {
	a := atan2(sin(x), cos(x))
	b := a
	if a < 0 {
		b = a + T(2*math.Pi)
	}
	if b >= T(2*math.Pi) {
		return 0
	}
	return abs(b)
}

func wrapSigned[T Float](x T) T {
	a := atan2(sin(x), cos(x))
	if a <= -T(math.Pi) {
		return T(math.Pi)
	}
	return a
}

// EquinoctialToState returns the state of the modified equinoctial elements:
// w = 1 + f cos l + g sin l, r = p/w (cos l fhat + sin l ghat), v = sqrt(mu/p)
// (-(g + sin l) fhat + (f + cos l) ghat). Lengths in L, velocities in L/t, mu in
// L³/t², l in radians. InvalidInputError names p, f, g, h, k, l, then mu;
// NoValueError reports w <= 0 or a result that is not finite.
func EquinoctialToState[T Float](elements Equinoctial[T], mu T) (State[T], error) {
	if err := firstError(checkEquinoctial(elements), checkPositive("mu", mu)); err != nil {
		return State[T]{}, err
	}
	p, f, g := elements.P, elements.F, elements.G
	cl, sl := cos(elements.L), sin(elements.L)
	w := T(1+T(f*cl)) + T(g*sl)
	if w <= 0 {
		return State[T]{}, noValue("no point of the conic at this longitude")
	}
	fhat, ghat := equinoctialFrame(elements.H, elements.K)
	r := Scale(p/w, Add(Scale(cl, fhat), Scale(sl, ghat)))
	v := Scale(sqrt(mu/p), Add(Scale(-(g + sl), fhat), Scale(f+cl, ghat)))
	if err := finiteResults(r[0], r[1], r[2], v[0], v[1], v[2]); err != nil {
		return State[T]{}, err
	}
	return State[T]{r, v}, nil
}

// StateToEquinoctial returns the modified equinoctial elements of a state:
// hv = r x v, p = |hv|²/mu, h = -hy/c, k = hx/c with c = |hv| + hz (or
// (hx²+hy²)/(|hv| - hz) for hz < 0), f and g from the eccentricity vector, l in
// [0, 2 pi). Lengths in L, velocities in L/t, mu in L³/t², angles in radians.
// InvalidInputError names r (not finite or zero), v, then mu; NoValueError
// reports radial motion, inclination pi or a result that is not finite.
func StateToEquinoctial[T Float](state State[T], mu T) (Equinoctial[T], error) {
	r, v := state.R, state.V
	if !finiteVector(r) {
		return Equinoctial[T]{}, invalid("r", "must be finite")
	}
	rn := Norm(r)
	if rn == 0 {
		return Equinoctial[T]{}, invalid("r", "must be nonzero")
	}
	if !finiteVector(v) {
		return Equinoctial[T]{}, invalid("v", "must be finite")
	}
	if err := checkPositive("mu", mu); err != nil {
		return Equinoctial[T]{}, err
	}
	hv := Cross(r, v)
	hn := Norm(hv)
	if hn == 0 {
		return Equinoctial[T]{}, noValue("radial motion has no orbital frame")
	}
	c := hn + hv[2]
	if hv[2] < 0 {
		c = T(T(hv[0]*hv[0])+T(hv[1]*hv[1])) / (hn - hv[2])
	}
	if c == 0 {
		return Equinoctial[T]{}, noValue("inclination pi has no equinoctial frame")
	}
	h, k := -hv[1]/c, hv[0]/c
	fhat, ghat := equinoctialFrame(h, k)
	ev := Sub(Scale(1/mu, Cross(v, hv)), Scale(1/rn, r))
	l := atan2(Dot(r, ghat), Dot(r, fhat))
	if l < 0 {
		l += T(2 * math.Pi)
	}
	if l >= T(2*math.Pi) {
		l = 0
	}
	return checkedEquinoctial(Equinoctial[T]{P: T(hn*hn) / mu, F: Dot(ev, fhat), G: Dot(ev, ghat), H: h, K: k, L: abs(l)})
}

// ClassicalToEquinoctial returns f = e cos(argp+raan), g = e sin(argp+raan),
// h = tan(i/2) cos raan, k = tan(i/2) sin raan and l = raan+argp+nu (not
// reduced). P is in L, angles in radians. InvalidInputError names p, e, i, raan,
// argp, nu; NoValueError reports a result that is not finite.
func ClassicalToEquinoctial[T Float](elements Classical[T]) (Equinoctial[T], error) {
	c := elements
	if err := firstError(checkPositive("p", c.P), checkConicE(c.E), checkInclination(c.I), checkFinite("raan", c.Raan), checkFinite("argp", c.Argp), checkFinite("nu", c.Nu)); err != nil {
		return Equinoctial[T]{}, err
	}
	t := tan(c.I * 0.5)
	lp := c.Argp + c.Raan
	return checkedEquinoctial(Equinoctial[T]{P: c.P, F: c.E * cos(lp), G: c.E * sin(lp), H: t * cos(c.Raan), K: t * sin(c.Raan), L: T(c.Raan+c.Argp) + c.Nu})
}

// EquinoctialToClassical returns e = hypot(f, g), i = 2 atan(hypot(h, k)),
// raan in [0, 2 pi), argp in [0, 2 pi) and nu in (-pi, pi]. P is in L, angles in
// radians. InvalidInputError names p, f, g, h, k, l; NoValueError reports a
// result that is not finite.
func EquinoctialToClassical[T Float](elements Equinoctial[T]) (Classical[T], error) {
	if err := checkEquinoctial(elements); err != nil {
		return Classical[T]{}, err
	}
	f, g, h, k := elements.F, elements.G, elements.H, elements.K
	e, err := value(hypot(f, g))
	if err != nil {
		return Classical[T]{}, err
	}
	t := hypot(h, k)
	var raan, lp T
	if t != 0 {
		raan = wrapPositive(atan2(k, h))
	}
	if e != 0 {
		lp = atan2(g, f)
	}
	return Classical[T]{P: elements.P, E: e, I: 2 * atan(t), Raan: raan, Argp: wrapPositive(lp - raan), Nu: wrapSigned(elements.L - lp)}, nil
}

func longitudeE[T Float](f, g T, name string, angle T) (T, error) {
	if err := firstError(checkFinite("f", f), checkFinite("g", g)); err != nil {
		return 0, err
	}
	e := hypot(f, g)
	if err := firstError(checkEllipticE(e), checkFinite(name, angle)); err != nil {
		return 0, err
	}
	return e, nil
}

// MeanLongitudeFromTrue returns the mean longitude in [0, 2 pi) from the true
// longitude with the equinoctial equation F - f sin F + g cos F. Angles in
// radians. InvalidInputError names f, g, e (hypot(f, g) not in [0, 1)) or
// true_longitude.
func MeanLongitudeFromTrue[T Float](f T, g T, trueLongitude T) (T, error) {
	e, err := longitudeE(f, g, "true_longitude", trueLongitude)
	if err != nil {
		return 0, err
	}
	l := wrapPositive(trueLongitude)
	if e == 0 {
		return l, nil
	}
	s := sqrt(T((1 - e) * (1 + e)))
	sl, cl := sin(l), cos(l)
	bigF := l + 2*atan2(T(g*cl)-T(f*sl), T(T(1+s)+T(f*cl))+T(g*sl))
	return wrapPositive(T(bigF-T(f*sin(bigF))) + T(g*cos(bigF))), nil
}

// EccentricLongitudeFromMean solves F - f sin F + g cos F = mean longitude by a
// bracketed Newton iteration (at most 100 steps) and returns F in [0, 2 pi).
// Angles in radians. InvalidInputError names f, g, e (hypot(f, g) not in
// [0, 1)) or mean_longitude; NoConvergenceError reports 100 steps without
// convergence.
func EccentricLongitudeFromMean[T Float](f T, g T, meanLongitude T) (T, error) {
	e, err := longitudeE(f, g, "mean_longitude", meanLongitude)
	if err != nil {
		return 0, err
	}
	mean := wrapPositive(meanLongitude)
	if e == 0 {
		return mean, nil
	}
	low, high, ecc := mean-e, mean+e, mean
	for range 100 {
		s, c := sin(ecc), cos(ecc)
		residual := T(T(ecc-mean)-T(f*s)) + T(g*c)
		if residual == 0 {
			return wrapPositive(ecc), nil
		}
		if residual < 0 {
			low = ecc
		} else {
			high = ecc
		}
		step := residual / (1 - T(f*c) - T(g*s))
		if abs(step) <= T(T(2*epsilon[T]())*abs(ecc)) {
			return wrapPositive(ecc), nil
		}
		if next := ecc - step; next > low && next < high {
			ecc = next
		} else {
			ecc = low + T((high-low)*0.5)
		}
	}
	return 0, &NoConvergenceError{Reason: "equinoctial Kepler equation did not converge in 100 steps"}
}

// TrueLongitudeFromMean returns the true longitude in [0, 2 pi) from the mean
// longitude: the eccentric longitude, then TrueFromEccentric of F - lp plus lp
// with lp = atan2(g, f). Angles in radians. Errors are those of
// EccentricLongitudeFromMean.
func TrueLongitudeFromMean[T Float](f T, g T, meanLongitude T) (T, error) {
	ecc, err := EccentricLongitudeFromMean(f, g, meanLongitude)
	if err != nil {
		return 0, err
	}
	e := hypot(f, g)
	if e == 0 {
		return ecc, nil
	}
	lp := atan2(g, f)
	nu, err := TrueFromEccentric(ecc-lp, e)
	if err != nil {
		return 0, err
	}
	return wrapPositive(nu + lp), nil
}
