package orbit

// Circular restricted three-body functions, ported from src/three_body.rs.
// Units: the normalized system has the two bodies at distance 1, total mass 1
// and angular rate 1; m is the mass of the smaller body in that system.

// LagrangePoints holds the five equilibrium points in the rotating frame.
type LagrangePoints[T Float] struct{ L1, L2, L3, L4, L5 [3]T }

const threeBodyNewtonSteps = 200

func checkMassM[T Float](m T) error {
	return inputError(isFinite(m) && m > 0 && m <= 0.5, "m", "must be finite, greater than 0 and at most 1/2")
}

func checkParts[T Float](name string, v [3]T) error {
	for _, x := range v {
		if err := checkFinite(name, x); err != nil {
			return err
		}
	}
	return nil
}

func threeBodyDistances[T Float](r [3]T, m T) (r1, r2 T, err error) {
	x, y, z := r[0], r[1], r[2]
	r1 = sqrt((x+m)*(x+m) + y*y + z*z)
	r2 = sqrt((x-1+m)*(x-1+m) + y*y + z*z)
	if r1 > 0 && r2 > 0 {
		return r1, r2, nil
	}
	return 0, 0, invalid("r", "must not be at a body")
}

func checkScale[T Float](name string, a T) error {
	return inputError(isFinite(a) && a > 0, name, "must be finite and greater than 0")
}

// Cr3bpMassRatio returns m2/(m1+m2), the mass ratio of the smaller body. m1 and m2 use one mass unit. InvalidInputError names m1 or m2 (m2 must not exceed m1); NoValueError reports a nonfinite result.
func Cr3bpMassRatio[T Float](m1, m2 T) (T, error) {
	if err := checkScale("m1", m1); err != nil {
		return 0, err
	}
	if err := checkScale("m2", m2); err != nil {
		return 0, err
	}
	if m2 > m1 {
		return 0, invalid("m2", "must not exceed m1")
	}
	return value(m2 / (m1 + m2))
}

// Cr3bpAcceleration returns the acceleration in the rotating normalized frame for position r, velocity v and mass ratio m. InvalidInputError names r, v, m, or r at a body; NoValueError reports a nonfinite part.
func Cr3bpAcceleration[T Float](r, v [3]T, m T) ([3]T, error) {
	if err := firstError(checkParts("r", r), checkParts("v", v), checkMassM(m)); err != nil {
		return [3]T{}, err
	}
	x, y, z := r[0], r[1], r[2]
	r1, r2, err := threeBodyDistances(r, m)
	if err != nil {
		return [3]T{}, err
	}
	k1 := (1 - m) / (r1 * r1 * r1)
	k2 := m / (r2 * r2 * r2)
	ax := 2*v[1] + x - k1*(x+m) - k2*(x-1+m)
	ay := -2*v[0] + y*(1-k1-k2)
	az := -z * (k1 + k2)
	var out [3]T
	for i, p := range [3]T{ax, ay, az} {
		q, err := value(p)
		if err != nil {
			return [3]T{}, err
		}
		out[i] = q
	}
	return out, nil
}

// JacobiConstant returns x²+y²+2(1-m)/r1+2m/r2-|v|² for position r, velocity v and mass ratio m. Errors as Cr3bpAcceleration.
func JacobiConstant[T Float](r, v [3]T, m T) (T, error) {
	if err := firstError(checkParts("r", r), checkParts("v", v), checkMassM(m)); err != nil {
		return 0, err
	}
	r1, r2, err := threeBodyDistances(r, m)
	if err != nil {
		return 0, err
	}
	v2 := v[0]*v[0] + v[1]*v[1] + v[2]*v[2]
	return value(r[0]*r[0] + r[1]*r[1] + 2*(1-m)/r1 + 2*m/r2 - v2)
}

func safeNewton[T Float](f func(T) (T, T), rising bool, lo, hi, start T) (T, error) {
	g := start
	if !isFinite(start) || start <= lo || start >= hi {
		g = (lo + hi) / 2
	}
	for i := 0; i < threeBodyNewtonSteps; i++ {
		fv, fp := f(g)
		if !isFinite(fv) || !isFinite(fp) {
			return 0, noValue("the collinear equation is not finite")
		}
		if fv == 0 {
			return g, nil
		}
		if (fv > 0) == rising {
			hi = g
		} else {
			lo = g
		}
		next := g - fv/fp
		if !isFinite(next) || next <= lo || next >= hi {
			next = (lo + hi) / 2
		}
		step := abs(next - g)
		g = next
		if step <= 2*epsilon[T]()*abs(g) {
			return g, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "the collinear Lagrange point search did not converge"}
}

// NewLagrangePoints returns the five Lagrange points for mass ratio m (0 < m <= 1/2) in the normalized rotating frame. L1 to L3 lie on the x axis, L4 and L5 at y = ±sqrt(3)/2. InvalidInputError names m; NoValueError and NoConvergenceError report a failed search.
func NewLagrangePoints[T Float](m T) (LagrangePoints[T], error) {
	if err := checkMassM(m); err != nil {
		return LagrangePoints[T]{}, err
	}
	third := T(1) / 3
	g0 := cbrt(m * third)
	g1, err := safeNewton(func(g T) (T, T) {
		a := 1 - g
		return (1 - m - g) - (1-m)/(a*a) + m/(g*g), -1 - 2*(1-m)/(a*a*a) - 2*m/(g*g*g)
	}, false, 0, 1, g0)
	if err != nil {
		return LagrangePoints[T]{}, err
	}
	g2, err := safeNewton(func(g T) (T, T) {
		a := 1 + g
		return (1 - m + g) - (1-m)/(a*a) - m/(g*g), 1 + 2*(1-m)/(a*a*a) + 2*m/(g*g*g)
	}, true, 0, 1, g0)
	if err != nil {
		return LagrangePoints[T]{}, err
	}
	g3, err := safeNewton(func(g T) (T, T) {
		a := 1 + g
		return -m - g + (1-m)/(g*g) + m/(a*a), -1 - 2*(1-m)/(g*g*g) - 2*m/(a*a*a)
	}, false, 0, 1, 1-T(7)/T(12)*m)
	if err != nil {
		return LagrangePoints[T]{}, err
	}
	h := sqrt(T(3)) / 2
	x45 := T(0.5) - m
	return LagrangePoints[T]{
		L1: [3]T{1 - m - g1, 0, 0},
		L2: [3]T{1 - m + g2, 0, 0},
		L3: [3]T{-m - g3, 0, 0},
		L4: [3]T{x45, h, 0},
		L5: [3]T{x45, -h, 0},
	}, nil
}

// Cr3bpAngularRate returns sqrt(muTotal/a³) in 1/t. muTotal uses L³/t² and a uses L. InvalidInputError names the first bad argument.
func Cr3bpAngularRate[T Float](muTotal, a T) (T, error) {
	if err := firstError(checkScale("mu_total", muTotal), checkScale("a", a)); err != nil {
		return 0, err
	}
	return value(sqrt(muTotal / (a * a * a)))
}

func cr3bpScale[T Float](s State[T], a, n T, toSI bool) (State[T], error) {
	if err := firstError(checkScale("a", a), checkScale("n", n), checkParts("state", s.R), checkParts("state", s.V)); err != nil {
		return State[T]{}, err
	}
	w := a * n
	var out State[T]
	for i := 0; i < 3; i++ {
		var r, v T
		if toSI {
			r, v = s.R[i]*a, s.V[i]*w
		} else {
			r, v = s.R[i]/a, s.V[i]/w
		}
		var err error
		if out.R[i], err = value(r); err != nil {
			return State[T]{}, err
		}
		if out.V[i], err = value(v); err != nil {
			return State[T]{}, err
		}
	}
	return out, nil
}

// Cr3bpToSI converts a normalized state to length a and angular rate n units: positions times a, velocities times a*n. InvalidInputError names a, n or state.
func Cr3bpToSI[T Float](s State[T], a, n T) (State[T], error) { return cr3bpScale(s, a, n, true) }

// Cr3bpFromSI is the inverse of Cr3bpToSI: positions over a, velocities over a*n.
func Cr3bpFromSI[T Float](s State[T], a, n T) (State[T], error) { return cr3bpScale(s, a, n, false) }

// Cr3bpTimeToSI returns t/n, the normalized time t in time units for angular rate n. InvalidInputError names t or n.
func Cr3bpTimeToSI[T Float](t, n T) (T, error) {
	if err := firstError(checkFinite("t", t), checkScale("n", n)); err != nil {
		return 0, err
	}
	return value(t / n)
}

// Cr3bpTimeFromSI returns t*n, the time t as normalized time. InvalidInputError names t or n.
func Cr3bpTimeFromSI[T Float](t, n T) (T, error) {
	if err := firstError(checkFinite("t", t), checkScale("n", n)); err != nil {
		return 0, err
	}
	return value(t * n)
}
