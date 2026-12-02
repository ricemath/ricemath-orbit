package orbit

import "math"

type universalCoeff[T Float] struct{ r0, rvOverSqrtMu, alpha, target, negDt T }

func universalSameSign[T Float](a, b T) bool {
	return (a > 0 && b > 0) || (a < 0 && b < 0)
}

func universalInBracket[T Float](chi, lo, hi T) bool {
	if !isFinite(chi) {
		return false
	}
	if lo > hi {
		lo, hi = hi, lo
	}
	return chi >= lo && chi <= hi
}

func propagationStumpff[T Float](psi T) (T, T, error) {
	c2, err := StumpffC2(psi)
	if err != nil {
		return 0, 0, noValue("a Stumpff function has no finite value")
	}
	c3, err := StumpffC3(psi)
	if err != nil {
		return 0, 0, noValue("a Stumpff function has no finite value")
	}
	return c2, c3, nil
}

func universalResidual[T Float](c universalCoeff[T], chi T) (T, T, error) {
	psi := c.alpha * chi * chi
	c2, c3, err := propagationStumpff(psi)
	if err != nil {
		return 0, 0, err
	}
	chi2 := chi * chi
	f := T(T(T(c.rvOverSqrtMu*chi2*c2)+T((1-T(c.alpha*c.r0))*chi2*chi*c3))+T(c.r0*chi)) - c.target
	fp := T(T(chi2*c2)+T(c.rvOverSqrtMu*chi*(1-T(psi*c3)))) + T(c.r0*(1-T(psi*c2)))
	if !isFinite(f) || !isFinite(fp) {
		return 0, 0, noValue("the universal Kepler function is not finite")
	}
	return f, fp, nil
}

func universalBracket[T Float](c universalCoeff[T]) (T, T, error) {
	lo, hi := T(0), c.target/c.r0
	for range 2000 {
		if !isFinite(hi) || hi == 0 {
			return 0, 0, noValue("the bracket is not finite")
		}
		if _, _, err := universalResidual(c, hi); err == nil {
			break
		}
		hi *= .5
	}
	for range 2000 {
		f, _, err := universalResidual(c, hi)
		if err != nil {
			return 0, 0, err
		}
		if !universalSameSign(f, c.negDt) {
			return lo, hi, nil
		}
		lo, hi = hi, hi*2
		if !isFinite(hi) {
			return 0, 0, noValue("the bracket is not finite")
		}
	}
	return 0, 0, noValue("the universal anomaly bracket did not close")
}

func universalWithinULPs[T Float](step, chi, next, lo, hi, factor T) bool {
	scale := factor * epsilon[T]()
	return step <= scale*fmax(abs(chi), abs(next)) || abs(hi-lo) <= scale*fmax(abs(lo), abs(hi))
}

func universalNewton[T Float](c universalCoeff[T], lo, hi T) (T, error) {
	chi, older, bisect := hi, hi, false
	for range 200 {
		f, fp, err := universalResidual(c, chi)
		if err != nil {
			return 0, err
		}
		if f == 0 {
			return value(chi)
		}
		proposed := chi - f/fp
		widthBefore := abs(hi - lo)
		next := T(lo*.5) + T(hi*.5)
		if !bisect && universalInBracket(proposed, lo, hi) {
			next = proposed
		}
		step := abs(next - chi)
		fNext, _, err := universalResidual(c, next)
		if err != nil {
			return 0, err
		}
		if universalSameSign(fNext, c.negDt) {
			lo = next
		} else {
			hi = next
		}
		bisect = !bisect && abs(hi-lo) > .5*widthBefore
		if fNext == 0 || universalWithinULPs(step, chi, next, lo, hi, 2) {
			return value(next)
		}
		if next == older && universalWithinULPs(step, chi, next, lo, hi, 256) {
			if abs(f) <= abs(fNext) {
				return value(chi)
			}
			return value(next)
		}
		older, chi = chi, next
	}
	return 0, &NoConvergenceError{Reason: "universal anomaly"}
}

// UniversalAnomaly solves (rv0/sqrt(mu))*chi²*c2+(1-alpha*r0)*chi³*c3+r0*chi=sqrt(mu)*dt,
// psi=alpha*chi². chi uses sqrt(L), r0 L, rv0 L²/t, alpha 1/L, dt t, mu L³/t².
// InvalidInputError names the first bad argument in signature order; NoValueError reports
// overflow or a failed bracket; NoConvergenceError reports the Newton step limit.
func UniversalAnomaly[T Float](r0 T, rv0 T, alpha T, dt T, mu T) (T, error) {
	if err := firstError(checkPositive("r0", r0), checkFinite("rv0", rv0), checkFinite("alpha", alpha), checkFinite("dt", dt), checkPositive("mu", mu)); err != nil {
		return 0, err
	}
	if dt == 0 {
		return 0, nil
	}
	sqrtMu := sqrt(mu)
	c := universalCoeff[T]{r0, rv0 / sqrtMu, alpha, sqrtMu * dt, -dt}
	if !isFinite(c.rvOverSqrtMu) || !isFinite(c.target) {
		return 0, noValue("the universal anomaly scale is not finite")
	}
	lo, hi, err := universalBracket(c)
	if err != nil {
		return 0, err
	}
	return universalNewton(c, lo, hi)
}

func propagationState[T Float](s State[T], r0, mu, dt T) (State[T], error) {
	sqrtMu, rv0 := sqrt(mu), Dot(s.R, s.V)
	alpha := 2/r0 - Dot(s.V, s.V)/mu
	if !isFinite(alpha) {
		return State[T]{}, noValue("alpha is not a finite value of the type")
	}
	chi, err := UniversalAnomaly(r0, rv0, alpha, dt, mu)
	if err != nil {
		return State[T]{}, err
	}
	psi := alpha * chi * chi
	c2, c3, err := propagationStumpff(psi)
	if err != nil {
		return State[T]{}, err
	}
	chi2 := chi * chi
	f := 1 - chi2*c2/r0
	g := chi * (T(r0*(1-T(psi*c3))) + T((rv0/sqrtMu)*chi*c2)) / sqrtMu
	r1 := Add(Scale(f, s.R), Scale(g, s.V))
	n := Norm(r1)
	if !isFinite(n) || n <= 0 {
		return State[T]{}, noValue("the propagated radius is not finite and greater than 0")
	}
	fdot := sqrtMu * chi * (T(psi*c3) - 1) / (r0 * n)
	gdot := 1 - chi2*c2/n
	v1 := Add(Scale(fdot, s.R), Scale(gdot, s.V))
	return State[T]{r1, v1}, finiteResults(r1[0], r1[1], r1[2], v1[0], v1[1], v1[2])
}

// Propagate advances any conic with r1=f*r+g*v, v1=fdot*r+gdot*v using the universal anomaly.
// R uses L, V L/t, dt t and mu L³/t². Zero dt preserves bits. InvalidInputError checks
// r (finite, nonzero), v, dt, mu, then derived anomaly inputs in that order.
// NoValueError reports overflow or zero output radius; NoConvergenceError reports the solver limit.
func Propagate[T Float](state State[T], dt T, mu T) (State[T], error) {
	if !finiteVector(state.R) {
		return State[T]{}, invalid("r", "must be finite")
	}
	r0 := Norm(state.R)
	if r0 == 0 {
		return State[T]{}, invalid("r", "must not be the zero vector")
	}
	if err := firstError(inputError(finiteVector(state.V), "v", "must be finite"), checkFinite("dt", dt), checkPositive("mu", mu)); err != nil {
		return State[T]{}, err
	}
	if dt == 0 {
		return state, nil
	}
	return propagationState(state, r0, mu, dt)
}

func secularSignedAngle[T Float](angle T) (T, error) {
	wrapped := angle - T(T(2*math.Pi)*round(angle/T(2*math.Pi)))
	if abs(angle) > 1/epsilon[T]() {
		wrapped = atan2(sin(angle), cos(angle))
	}
	if _, err := value(wrapped); err != nil {
		return 0, err
	}
	if wrapped <= -T(math.Pi) {
		wrapped += T(2 * math.Pi)
	} else if wrapped > T(math.Pi) {
		wrapped -= T(2 * math.Pi)
	}
	return value(wrapped)
}

func secularPositiveAngle[T Float](angle T) (T, error) {
	signed, err := secularSignedAngle(angle)
	if err != nil {
		return 0, err
	}
	positive := signed + T(0)
	if signed < 0 {
		positive = signed + T(2*math.Pi)
	}
	if positive >= T(2*math.Pi) {
		return 0, nil
	}
	return positive, nil
}

func secularAdvanceAngle[T Float](angle, rate, dt T, positive bool) (T, error) {
	delta, err := value(rate * dt)
	if err != nil {
		return 0, err
	}
	advanced, err := value(angle + delta)
	if err != nil {
		return 0, err
	}
	if positive {
		return secularPositiveAngle(advanced)
	}
	return secularSignedAngle(advanced)
}

// PropagateJ2Secular advances elliptic mean elements by angle1=angle+rate*dt,
// with NewJ2Rates and M1=M+meanAnomalyDot*dt converted back to true anomaly.
// P and rEq use L, dt t, mu L³/t², angles radians, j2 dimensionless. P,E,I are kept.
// InvalidInputError checks p,e,i,raan,argp,nu,dt,mu,j2,r_eq in order; NoValueError
// reports nonfinite derived values; NoConvergenceError reports the elliptic solver limit.
func PropagateJ2Secular[T Float](elements Classical[T], dt T, mu T, j2 T, rEq T) (Classical[T], error) {
	c := elements
	err := firstError(checkPositive("p", c.P), checkEllipticE(c.E), checkInclination(c.I), checkFinite("raan", c.Raan), checkFinite("argp", c.Argp), checkFinite("nu", c.Nu), checkFinite("dt", dt), checkPositive("mu", mu), checkFinite("j2", j2), checkPositive("r_eq", rEq))
	if err != nil {
		return Classical[T]{}, err
	}
	a, err := value(c.P / ((1 - c.E) * (1 + c.E)))
	if err != nil {
		return Classical[T]{}, err
	}
	rates, err := NewJ2Rates(a, c.E, c.I, mu, j2, rEq)
	if err != nil {
		return Classical[T]{}, err
	}
	mean, err := composeAnomaly(c.Nu, c.E, EccentricFromTrue[T], MeanFromEccentric[T])
	if err != nil {
		return Classical[T]{}, err
	}
	mean1, err := secularAdvanceAngle(mean, rates.MeanAnomalyDot, dt, false)
	if err != nil {
		return Classical[T]{}, err
	}
	c.Raan, err = secularAdvanceAngle(c.Raan, rates.RaanDot, dt, true)
	if err != nil {
		return Classical[T]{}, err
	}
	c.Argp, err = secularAdvanceAngle(c.Argp, rates.ArgpDot, dt, true)
	if err != nil {
		return Classical[T]{}, err
	}
	nu, err := TrueFromMean(mean1, c.E)
	if err != nil {
		return Classical[T]{}, err
	}
	c.Nu, err = secularSignedAngle(nu)
	return c, err
}
