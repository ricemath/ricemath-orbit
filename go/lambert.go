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
	lambertChecked[T]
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

// lambertChecked retains the first error from pure scalar evaluations.
type lambertChecked[T Float] struct{ err error }

func (c *lambertChecked[T]) take(v T, err error) T {
	if c.err == nil {
		c.err = err
	}
	return v
}

func (q *lambertEquation[T]) sample(coordinate T) (T, T) {
	c := &q.lambertChecked
	psi := q.psi(coordinate)
	c2, c3 := c.take(StumpffC2(psi)), c.take(StumpffC3(psi))
	b, y := sqrt(T(2))*q.a, coordinate
	if !q.short {
		y = c.take(value(q.y0 + T(b*psi*c.take(StumpffC2(psi/4))/4)))
	}
	if y < 0 {
		return y, -q.tof
	}
	chi := sqrt(y / c2)
	time := T(chi*chi*chi*c3) + T(q.a*sqrt(y))
	if psi < -1 && q.a < 0 {
		s := sqrt(-psi)
		h, hcos := sinh(s/2), cosh(s/2)
		numerator := T(q.radii*(T(2*h*hcos)-s)) + T(b*(T(s*hcos)-2*h))
		time = sqrt(y) * numerator / (2 * sqrt(T(2)) * h * h * h)
	}
	residual := c.take(value(time/q.sqrtMu - q.tof))
	return y, residual
}

func (q *lambertEquation[T]) multiSample(psi T) (T, T) {
	c := &q.lambertChecked
	c2, c3 := c.take(StumpffC2(psi)), c.take(StumpffC3(psi))
	y := q.radii + T(q.a*(T(psi*c3)-1)/sqrt(c2))
	chi := sqrt(y / c2)
	c.take(value(y))
	residual := c.take(value((T(chi*chi*chi*c3)+T(q.a*sqrt(y)))/q.sqrtMu - q.tof))
	return y, residual
}

func (q *lambertEquation[T]) slope(psi T) T {
	c := &q.lambertChecked
	c2, c3 := c.take(StumpffC2(psi)), c.take(StumpffC3(psi))
	y, _ := q.multiSample(psi)
	d2, d3 := (1-T(psi*c3)-T(2*c2))/(2*psi), (c2-T(3*c3))/(2*psi)
	dy, chi := q.a*sqrt(c2)/4, sqrt(y/c2)
	v := c.take(value(T(chi*chi*chi*(d3+T(3*T(0.5)*c3*(dy/y-d2/c2)))) + T(q.a*dy/(2*sqrt(y)))))
	return v
}

// bisect resolves a monotonic function to adjacent coordinates. Only time
// roots stop at exact zero; locating the minimum keeps the derivative bracket.
func (q *lambertEquation[T]) bisect(lo, hi T, increasing, root bool, f func(T) T) (T, T) {
	for range 300 {
		mid := lo + T((hi-lo)*T(0.5))
		if mid <= lo || mid >= hi || q.err != nil {
			return lo, hi
		}
		r := f(mid)
		if root && r == 0 {
			return mid, mid
		}
		if (r < 0) == increasing {
			lo = mid
		} else {
			hi = mid
		}
	}
	if root {
		q.take(0, &NoConvergenceError{Reason: "multi-revolution Lambert time equation"})
	}
	return lo, hi
}

func (q *lambertEquation[T]) solveMulti(revs uint32, right bool) T {
	n := T(T(revs>>16)*65536) + T(revs&65535)
	limit := T(4) * T(math.Pi) * T(math.Pi)
	low, high := limit*n*n, limit*T(n+1)*T(n+1)
	if high-low <= 16*epsilon[T]()*high {
		return q.take(0, noValue("revolution interval is not representable"))
	}
	lo, hi := q.bisect(low, high, true, false, q.slope)
	minimum := lo + T((hi-lo)*T(0.5))
	_, residual := q.multiSample(minimum)
	if residual > 0 {
		return q.take(0, noValue("time below multi-revolution minimum"))
	}
	if residual == 0 {
		return minimum
	}
	lo, hi = low, minimum
	if right {
		lo, hi = minimum, high
	}
	lo, hi = q.bisect(lo, hi, right, true, func(x T) T { _, r := q.multiSample(x); return r })
	if lo <= low {
		return hi
	}
	if hi >= high {
		return lo
	}
	_, a := q.multiSample(lo)
	_, b := q.multiSample(hi)
	return lambertCloser(lo, hi, a, b)
}

func lambertCloser[T Float](lo, hi, a, b T) T {
	if abs(a) < abs(b) {
		return lo
	}
	return hi
}

func (q *lambertEquation[T]) solve() T {
	limit := T(4) * T(math.Pi) * T(math.Pi)
	hi, lo := limit*T(1-epsilon[T]()), -limit
	if q.short {
		hi, lo = q.y0, 0
	}
	for step := 0; step < 2000 && q.err == nil; step++ {
		_, r := q.sample(lo)
		if r <= 0 {
			break
		}
		if step == 1999 {
			q.take(0, noValue("Lambert time bracket limit"))
		}
		lo *= 2
	}
	_, lr := q.sample(lo)
	_, hr := q.sample(hi)
	lower, upper := [3]T{lo, lr, lr}, [3]T{hi, hr, hr}
	previous, hadPrevious := false, false
	for range 300 {
		width := upper[0] - lower[0]
		tiny := T(math.Float64frombits(0x0010000000000000))
		if is32[T]() {
			tiny = T(math.Float32frombits(0x00800000))
		}
		magnitude := fmax(fmax(abs(lower[0]), abs(upper[0])), tiny)
		if width <= 2*epsilon[T]()*magnitude || q.err != nil {
			return lambertCloser(lower[0], upper[0], lower[1], upper[1])
		}
		candidate, fraction := -lower[2]/(upper[2]-lower[2]), T(0.5)
		if candidate > T(1)/10 && candidate < T(9)/10 {
			fraction = candidate
		}
		coordinate := lower[0] + T(fraction*width)
		_, r := q.sample(coordinate)
		if r == 0 {
			return coordinate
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
	return q.take(0, &NoConvergenceError{Reason: "Lambert time equation"})
}

func lambertCheck[T Float](r1, r2 [3]T, tof, mu T) error {
	return firstError(checkVector("r1", r1), checkVector("r2", r2), checkPositive("tof", tof), checkPositive("mu", mu))
}

type lambertGeometry[T Float] struct {
	lambertChecked[T]
	n1, n2, crNorm, product, halfCos, a, y0 T
	cr                                      [3]T
	short                                   bool
}

func lambertEndpoints[T Float](r1, r2 [3]T, d Direction, err error) lambertGeometry[T] {
	g := lambertGeometry[T]{lambertChecked: lambertChecked[T]{err}}
	c := &g.lambertChecked
	g.n1, g.n2, g.cr = c.take(value(Norm(r1))), c.take(value(Norm(r2))), Cross(r1, r2)
	g.crNorm = c.take(value(Norm(g.cr)))
	if g.crNorm == 0 && c.err == nil {
		c.err = noValue("collinear positions do not fix a transfer plane")
	}
	g.product = c.take(value(Dot(r1, r2)))
	g.short = (g.cr[2] >= 0) == (d == DirectionPrograde)
	return g
}

func (g *lambertGeometry[T]) transfer() {
	theta := atan2(g.crNorm, g.product)
	tm := T(-1)
	if g.short {
		tm = 1
	}
	g.halfCos = cos(theta / 2)
	if g.product < 0 {
		g.halfCos = sin(atan2(g.crNorm, -g.product) / 2)
	}
	rootProduct := sqrt(g.n1 * g.n2)
	g.a = g.take(value(tm * sqrt(T(2)) * rootProduct * g.halfCos))
	radialDifference := sqrt(g.n1) - sqrt(g.n2)
	quarterSin := sin(theta / 4)
	g.y0 = g.n1 + g.n2 + T(2*rootProduct*g.halfCos)
	if tm > 0 {
		g.y0 = T(radialDifference*radialDifference) + T(4*rootProduct*quarterSin*quarterSin)
	}
}

func lambertTransfer[T Float](r1, r2 [3]T, tof, mu T, d Direction, revs uint32, right bool) (Lambert[T], error) {
	g := lambertEndpoints(r1, r2, d, lambertCheck(r1, r2, tof, mu))
	g.transfer()
	q := lambertEquation[T]{lambertChecked: g.lambertChecked, radii: g.take(value(g.n1 + g.n2)), a: g.a, sqrtMu: sqrt(mu), tof: tof, y0: g.y0}
	q.err = g.err
	var coordinate, y T
	if revs > 0 {
		coordinate = q.solveMulti(revs, right)
		y, _ = q.multiSample(coordinate)
	} else {
		if g.a > 0 {
			_, residual := q.sample(0)
			q.short = residual > 0
		}
		coordinate = q.solve()
		y, _ = q.sample(coordinate)
	}
	if q.err != nil {
		return Lambert[T]{}, q.err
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
		v1, v2 = divideVector(v1, g), divideVector(v2, g)
	}
	return Lambert[T]{V1: v1, V2: v2}, firstError(finiteResults(v1[0], v1[1], v1[2]), finiteResults(v2[0], v2[1], v2[2]))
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
	g := lambertEndpoints(r1, r2, d, lambertCheck(r1, r2, 1, mu))
	n1, n2, crNorm, product, short := g.n1, g.n2, g.crNorm, g.product, g.short
	acuteHalf := atan2(crNorm, abs(product)) * T(0.5)
	halfCos := cos(acuteHalf)
	if product < 0 {
		halfCos = sin(acuteHalf)
	}
	c := &g.lambertChecked
	chord := c.take(value(Norm(Sub(r2, r1))))
	perimeter := c.take(value(n1 + n2 + chord))
	difference := c.take(value(2 * (n1 / perimeter) * halfCos * n2 * halfCos))
	return perimeter * T(0.5), difference, chord, short, c.err
}
