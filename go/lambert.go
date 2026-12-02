package orbit

import "math"

// NewLambert returns v1=(r2-f*r1)/g and v2=(gdot*r2-r1)/g without a full
// revolution, using the universal-variable time equation. Positions use L,
// tof uses t, mu uses L³/t² and velocities use L/t. InvalidInputError checks
// r1, r2, tof, mu in order. NoValueError reports collinearity or overflow;
// NoConvergenceError reports an unresolved time equation after 300 steps.
func NewLambert[T Float](r1, r2 [3]T, tof, mu T, direction Direction) (Lambert[T], error) {
	return lambertTransfer(r1, r2, tof, mu, direction, 0, false)
}

// LambertMulti solves the universal-variable time equation on the selected
// side of its minimum in (4π²N²,4π²(N+1)²). Positions use L, tof uses t,
// mu uses L³/t² and velocities use L/t. InvalidInputError checks r1, r2, tof,
// mu in order. NoValueError reports collinearity, overflow, an unrepresentable
// interval or time below its minimum. NoConvergenceError reports iteration exhaustion.
// Zero revolutions returns NewLambert on either branch.
func LambertMulti[T Float](r1, r2 [3]T, tof, mu T, direction Direction, revs uint32, rightBranch bool) (Lambert[T], error) {
	return lambertTransfer(r1, r2, tof, mu, direction, revs, rightBranch)
}

type lambertEquation[T Float] struct {
	radii, a, sqrtMu, tof, y0 T
	short                     bool
}

func (q lambertEquation[T]) psi(coordinate T) T {
	if !q.short {
		return coordinate
	}
	h := asinh(sqrt(fmax(q.y0-coordinate, 0) / (2 * sqrt(T(2)) * q.a)))
	return -16 * h * h
}

func (q lambertEquation[T]) sample(coordinate T) (T, T, error) {
	psi := q.psi(coordinate)
	c2, e := StumpffC2(psi)
	if e != nil {
		return 0, 0, e
	}
	c3, e := StumpffC3(psi)
	if e != nil {
		return 0, 0, e
	}
	b := sqrt(T(2)) * q.a
	y := coordinate
	if !q.short {
		quarter, e := StumpffC2(psi / 4)
		if e != nil {
			return 0, 0, e
		}
		y, e = value(q.y0 + T(b*psi*quarter/4))
		if e != nil {
			return 0, 0, e
		}
	}
	if y < 0 {
		return y, -q.tof, nil
	}
	chi := sqrt(y / c2)
	time := T(chi*chi*chi*c3) + T(q.a*sqrt(y))
	if psi < -1 && q.a < 0 {
		s := sqrt(-psi)
		h, c := sinh(s/2), cosh(s/2)
		numerator := T(q.radii*(T(2*h*c)-s)) + T(b*(T(s*c)-2*h))
		time = sqrt(y) * numerator / (2 * sqrt(T(2)) * h * h * h)
	}
	residual, e := value(time/q.sqrtMu - q.tof)
	return y, residual, e
}

func (q lambertEquation[T]) multiSample(psi T) (T, T, error) {
	c2, e := StumpffC2(psi)
	if e != nil {
		return 0, 0, e
	}
	c3, e := StumpffC3(psi)
	if e != nil {
		return 0, 0, e
	}
	y := q.radii + T(q.a*(T(psi*c3)-1)/sqrt(c2))
	chi := sqrt(y / c2)
	if _, e = value(y); e != nil {
		return 0, 0, e
	}
	residual, e := value((T(chi*chi*chi*c3)+T(q.a*sqrt(y)))/q.sqrtMu - q.tof)
	return y, residual, e
}

func (q lambertEquation[T]) slope(psi T) (T, error) {
	c2, e := StumpffC2(psi)
	if e != nil {
		return 0, e
	}
	c3, e := StumpffC3(psi)
	if e != nil {
		return 0, e
	}
	y, _, e := q.multiSample(psi)
	if e != nil {
		return 0, e
	}
	d2 := (1 - T(psi*c3) - T(2*c2)) / (2 * psi)
	d3 := (c2 - T(3*c3)) / (2 * psi)
	dy := q.a * sqrt(c2) / 4
	chi := sqrt(y / c2)
	return value(T(chi*chi*chi*(d3+T(3*T(0.5)*c3*(dy/y-d2/c2)))) + T(q.a*dy/(2*sqrt(y))))
}

func (q lambertEquation[T]) solveMulti(revs uint32, right bool) (T, error) {
	n := T(T(revs>>16)*65536) + T(revs&65535)
	limit := T(4) * T(math.Pi) * T(math.Pi)
	low, high := limit*n*n, limit*T(n+1)*T(n+1)
	if high-low <= 16*epsilon[T]()*high {
		return 0, noValue("revolution interval is not representable")
	}
	lo, hi := low, high
	for range 300 {
		mid := lo + T((hi-lo)*T(0.5))
		if mid <= lo || mid >= hi {
			break
		}
		slope, e := q.slope(mid)
		if e != nil {
			return 0, e
		}
		if slope < 0 {
			lo = mid
		} else {
			hi = mid
		}
	}
	minimum := lo + T((hi-lo)*T(0.5))
	_, residual, e := q.multiSample(minimum)
	if e != nil {
		return 0, e
	}
	if residual > 0 {
		return 0, noValue("time below multi-revolution minimum")
	}
	if residual == 0 {
		return minimum, nil
	}
	lo, hi = low, minimum
	if right {
		lo, hi = minimum, high
	}
	for range 300 {
		mid := lo + T((hi-lo)*T(0.5))
		if mid <= lo || mid >= hi {
			return q.multiEndpoint(lo, hi, low, high)
		}
		_, residual, e := q.multiSample(mid)
		if e != nil {
			return 0, e
		}
		if residual == 0 {
			return mid, nil
		}
		if (residual < 0) == right {
			lo = mid
		} else {
			hi = mid
		}
	}
	return 0, &NoConvergenceError{Reason: "multi-revolution Lambert time equation"}
}

func (q lambertEquation[T]) multiEndpoint(lo, hi, low, high T) (T, error) {
	if lo <= low {
		return hi, nil
	}
	if hi >= high {
		return lo, nil
	}
	_, a, e := q.multiSample(lo)
	if e != nil {
		return 0, e
	}
	_, b, e := q.multiSample(hi)
	if e != nil {
		return 0, e
	}
	if abs(a) < abs(b) {
		return lo, nil
	}
	return hi, nil
}

func (q lambertEquation[T]) bracket() (T, T, error) {
	limit := T(4) * T(math.Pi) * T(math.Pi)
	hi, lo := limit*T(1-epsilon[T]()), -limit
	if q.short {
		hi, lo = q.y0, 0
	}
	for step := 0; step < 2000; step++ {
		_, r, e := q.sample(lo)
		if e != nil {
			return 0, 0, e
		}
		if r <= 0 {
			break
		}
		if step == 1999 {
			return 0, 0, noValue("Lambert time bracket limit")
		}
		lo *= 2
	}
	return lo, hi, nil
}

func (q lambertEquation[T]) solve() (T, error) {
	lo, hi, e := q.bracket()
	if e != nil {
		return 0, e
	}
	_, lr, e := q.sample(lo)
	if e != nil {
		return 0, e
	}
	_, hr, e := q.sample(hi)
	if e != nil {
		return 0, e
	}
	lower, upper := [3]T{lo, lr, lr}, [3]T{hi, hr, hr}
	previous, hadPrevious := false, false
	for range 300 {
		width := upper[0] - lower[0]
		tiny := T(math.Float64frombits(0x0010000000000000))
		if is32[T]() {
			tiny = T(math.Float32frombits(0x00800000))
		}
		magnitude := fmax(fmax(abs(lower[0]), abs(upper[0])), tiny)
		if width <= 2*epsilon[T]()*magnitude {
			if abs(lower[1]) < abs(upper[1]) {
				return lower[0], nil
			}
			return upper[0], nil
		}
		candidate := -lower[2] / (upper[2] - lower[2])
		fraction := T(0.5)
		if candidate > T(1)/10 && candidate < T(9)/10 {
			fraction = candidate
		}
		coordinate := lower[0] + T(fraction*width)
		_, r, e := q.sample(coordinate)
		if e != nil {
			return 0, e
		}
		if r == 0 {
			return coordinate, nil
		}
		isLower := r < 0
		replaced, retained := &upper, &lower
		if isLower {
			replaced, retained = &lower, &upper
		}
		*replaced = [3]T{coordinate, r, r}
		if hadPrevious && previous == isLower {
			retained[2] *= T(0.5)
		} else {
			retained[2] = retained[1]
		}
		previous, hadPrevious = isLower, true
	}
	return 0, &NoConvergenceError{Reason: "Lambert time equation"}
}

func lambertCheck[T Float](r1, r2 [3]T, tof, mu T) error {
	for i, r := range [2][3]T{r1, r2} {
		if !isFinite(r[0]) || !isFinite(r[1]) || !isFinite(r[2]) || r == [3]T{} {
			return invalid([2]string{"r1", "r2"}[i], "must have finite parts and be nonzero")
		}
	}
	for i, x := range [2]T{tof, mu} {
		if !isFinite(x) || x <= 0 {
			return invalid([2]string{"tof", "mu"}[i], "must be finite and greater than 0")
		}
	}
	return nil
}

type lambertGeometry[T Float] struct {
	n1, n2, crNorm, product, halfCos, a, y0 T
	cr                                      [3]T
	short                                   bool
}

func lambertGeometryOf[T Float](r1, r2 [3]T, d Direction) (lambertGeometry[T], error) {
	var g lambertGeometry[T]
	var e error
	g.n1, e = value(Norm(r1))
	if e != nil {
		return g, e
	}
	g.n2, e = value(Norm(r2))
	if e != nil {
		return g, e
	}
	g.cr = Cross(r1, r2)
	g.crNorm, e = value(Norm(g.cr))
	if e != nil {
		return g, e
	}
	if g.crNorm == 0 {
		return g, noValue("collinear positions do not fix a transfer plane")
	}
	g.product, e = value(Dot(r1, r2))
	if e != nil {
		return g, e
	}
	theta := atan2(g.crNorm, g.product)
	g.short = (g.cr[2] >= 0) == (d == DirectionPrograde)
	tm := T(-1)
	if g.short {
		tm = 1
	}
	g.halfCos = cos(theta / 2)
	if g.product < 0 {
		g.halfCos = sin(atan2(g.crNorm, -g.product) / 2)
	}
	rootProduct := sqrt(g.n1 * g.n2)
	g.a, e = value(tm * sqrt(T(2)) * rootProduct * g.halfCos)
	if e != nil {
		return g, e
	}
	radialDifference := sqrt(g.n1) - sqrt(g.n2)
	quarterSin := sin(theta / 4)
	g.y0 = g.n1 + g.n2 + T(2*rootProduct*g.halfCos)
	if tm > 0 {
		g.y0 = T(radialDifference*radialDifference) + T(4*rootProduct*quarterSin*quarterSin)
	}
	return g, nil
}

func lambertTransfer[T Float](r1, r2 [3]T, tof, mu T, d Direction, revs uint32, right bool) (Lambert[T], error) {
	var zero Lambert[T]
	if e := lambertCheck(r1, r2, tof, mu); e != nil {
		return zero, e
	}
	g, e := lambertGeometryOf(r1, r2, d)
	if e != nil {
		return zero, e
	}
	radii, e := value(g.n1 + g.n2)
	if e != nil {
		return zero, e
	}
	q := lambertEquation[T]{radii: radii, a: g.a, sqrtMu: sqrt(mu), tof: tof, y0: g.y0}
	var coordinate, y T
	if revs > 0 {
		coordinate, e = q.solveMulti(revs, right)
		if e == nil {
			y, _, e = q.multiSample(coordinate)
		}
	} else {
		if g.a > 0 {
			_, residual, sampleErr := q.sample(0)
			if sampleErr != nil {
				return zero, sampleErr
			}
			q.short = residual > 0
		}
		coordinate, e = q.solve()
		if e == nil {
			y, _, e = q.sample(coordinate)
		}
	}
	if e != nil {
		return zero, e
	}
	return lambertVelocities(r1, r2, mu, g, q.psi(coordinate), y, revs > 0)
}

func lambertVelocities[T Float](r1, r2 [3]T, mu T, b lambertGeometry[T], psi, y T, multi bool) (Lambert[T], error) {
	g := b.a * sqrt(y/mu)
	var v1, v2 [3]T
	if b.halfCos < T(0.5) {
		c := cos(sqrt(psi) / 2)
		if psi < 0 {
			c = cosh(sqrt(-psi) / 2)
		}
		if multi && sin(sqrt(psi)/2) < 0 {
			c = -c
		}
		radial := c * sqrt(2*mu/y)
		vr1, vr2 := T(2*b.n2*b.halfCos*b.halfCos/g)-radial, radial-T(2*b.n1*b.halfCos*b.halfCos/g)
		e1, e2 := Scale(1/b.n1, r1), Scale(1/b.n2, r2)
		normal := Scale(1/b.crNorm, b.cr)
		sinTheta := b.crNorm / (b.n1 * b.n2)
		v1 = Add(Scale(vr1, e1), Scale(b.n2*sinTheta/g, Cross(normal, e1)))
		v2 = Add(Scale(vr2, e2), Scale(b.n1*sinTheta/g, Cross(normal, e2)))
	} else {
		v1 = Sub(r2, Scale(1-y/b.n1, r1))
		v2 = Sub(Scale(1-y/b.n2, r2), r1)
		for i := range v1 {
			v1[i] /= g
			v2[i] /= g
		}
	}
	for _, v := range [2][3]T{v1, v2} {
		for _, x := range v {
			if _, e := value(x); e != nil {
				return Lambert[T]{}, e
			}
		}
	}
	return Lambert[T]{V1: v1, V2: v2}, nil
}

// LambertMinEnergy returns a_m=s/2 in L and t_m=a_m*sqrt(a_m/mu)*factor
// in t, with factor=delta+sin(delta) for the short direction. Positions use L
// and mu uses L³/t². InvalidInputError checks r1, r2, mu in order;
// NoValueError reports collinear endpoints or unrepresentable results.
func LambertMinEnergy[T Float](r1, r2 [3]T, mu T, direction Direction) (T, T, error) {
	s, difference, chord, short, e := lambertBoundGeometry(r1, r2, mu, direction)
	if e != nil {
		return 0, 0, e
	}
	axis := s * T(0.5)
	delta := 2 * atan2(sqrt(chord), sqrt(difference))
	factor := delta + sin(delta)
	if !short {
		factor = T(T(2)*T(math.Pi)) - delta - sin(delta)
	}
	time := axis * sqrt(axis/mu) * factor
	axis, e = value(axis)
	if e != nil {
		return 0, 0, e
	}
	time, e = value(time)
	return axis, time, e
}

// LambertParabolicTime returns sqrt(2)*(s^(3/2) ∓ (s-c)^(3/2))/(3*sqrt(mu))
// in t, using a factored difference for the short direction. Positions use L
// and mu uses L³/t². InvalidInputError checks r1, r2, mu in order;
// NoValueError reports collinear endpoints or unrepresentable results.
func LambertParabolicTime[T Float](r1, r2 [3]T, mu T, direction Direction) (T, error) {
	s, difference, chord, short, e := lambertBoundGeometry(r1, r2, mu, direction)
	if e != nil {
		return 0, e
	}
	rootS, rootD := sqrt(s), sqrt(difference)
	numerator := T(s*rootS) + T(difference*rootD)
	if short {
		numerator = chord * ((s + T(rootS*rootD) + difference) / (rootS + rootD))
	}
	return value(sqrt(T(2)) * numerator / sqrt(mu) / 3)
}

func lambertBoundGeometry[T Float](r1, r2 [3]T, mu T, d Direction) (T, T, T, bool, error) {
	if e := lambertCheck(r1, r2, 1, mu); e != nil {
		return 0, 0, 0, false, e
	}
	// Bounds need no transfer coefficient or y0: validate only their own intermediates.
	n1, e := value(Norm(r1))
	if e != nil {
		return 0, 0, 0, false, e
	}
	n2, e := value(Norm(r2))
	if e != nil {
		return 0, 0, 0, false, e
	}
	cr := Cross(r1, r2)
	crNorm, e := value(Norm(cr))
	if e != nil {
		return 0, 0, 0, false, e
	}
	if crNorm == 0 {
		return 0, 0, 0, false, noValue("collinear positions do not fix a transfer plane")
	}
	product, e := value(Dot(r1, r2))
	if e != nil {
		return 0, 0, 0, false, e
	}
	short := (cr[2] >= 0) == (d == DirectionPrograde)
	acuteHalf := atan2(crNorm, abs(product)) * T(0.5)
	halfCos := cos(acuteHalf)
	if product < 0 {
		halfCos = sin(acuteHalf)
	}
	chord, e := value(Norm(Sub(r2, r1)))
	if e != nil {
		return 0, 0, 0, false, e
	}
	perimeter, e := value(n1 + n2 + chord)
	if e != nil {
		return 0, 0, 0, false, e
	}
	difference, e := value(2 * (n1 / perimeter) * halfCos * n2 * halfCos)
	return perimeter * T(0.5), difference, chord, short, e
}
