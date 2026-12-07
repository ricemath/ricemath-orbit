package orbit

import "math"

func keplerNewton[T Float](lo, hi T, f, df func(T) T) (T, error) {
	x := hi
	for step := 0; step < 100; step++ {
		fx := f(x)
		if fx == 0 {
			return x, nil
		}
		if fx > 0 {
			hi = x
		} else {
			lo = x
		}
		next := x - fx/df(x)
		if next < lo || next > hi || math.IsNaN(float64(next)) {
			next = (lo + hi) * .5
		}
		if abs(next-x) <= 2*epsilon[T]()*next {
			return next, nil
		}
		x = next
	}
	return 0, &NoConvergenceError{Reason: "Kepler's equation: the step limit was reached"}
}

func keplerResidual[T Float](m, e T, forward func(T, T) (T, error)) func(T) T {
	return func(x T) T {
		v, err := forward(x, e)
		if err != nil {
			maxValue := fromF64[T](math.MaxFloat64)
			if is32[T]() {
				maxValue = T(math.MaxFloat32)
			}
			return maxValue
		}
		return v - m
	}
}

// EccentricFromMean solves M=E-e sin E by safeguarded Newton iteration, retaining turns. Angles use radians; e is in [0,1). InvalidInputError names invalid arguments, NoConvergenceError reports the step limit, and NoValueError reports a nonfinite result.
func EccentricFromMean[T Float](meanAnomaly, e T) (T, error) {
	if err := firstError(checkFinite("mean_anomaly", meanAnomaly), checkEllipticE(e)); err != nil {
		return 0, err
	}
	if e == 0 {
		return value(meanAnomaly)
	}
	tau, pi := T(2*math.Pi), T(math.Pi)
	turns := round(meanAnomaly / tau)
	m := meanAnomaly - T(turns*tau)
	am, root := abs(m), T(0)
	if am >= pi {
		root = pi
	} else if am != 0 {
		resid := keplerResidual(am, e, MeanFromEccentric[T])
		hi, lo := fmin(am+e, pi), am
		c := cbrt(6 * am)
		if c < hi {
			if resid(c) >= 0 {
				hi = c
			} else if c > lo {
				lo = c
			}
		}
		rootResult, err := keplerNewton(lo, hi, resid, func(x T) T { s := sin(x * .5); return (1 - e) + T(2*e*s*s) })
		return checkedValue(copysign(rootResult, m)+T(turns*tau), err)
	}
	return value(copysign(root, m) + T(turns*tau))
}

// HyperbolicFromMean solves M=e sinh H-H by safeguarded Newton iteration. M and H are dimensionless; e>1. InvalidInputError names invalid arguments, NoConvergenceError reports the step limit, and NoValueError a nonfinite result.
func HyperbolicFromMean[T Float](meanAnomaly, e T) (T, error) {
	if err := firstError(checkFinite("mean_anomaly", meanAnomaly), checkHyperbolicE(e)); err != nil {
		return 0, err
	}
	am := abs(meanAnomaly)
	if am == 0 {
		return value(meanAnomaly)
	}
	resid := keplerResidual(am, e, MeanFromHyperbolic[T])
	lo, hi, b := asinh(am/e), fmin(am/(e-1), cbrt(6*am/e)), asinh(2*am/e)
	if b < hi && resid(b) >= 0 {
		hi = b
	}
	root, err := keplerNewton(lo, hi, resid, func(x T) T { s := sinh(x * .5); return (e - 1) + T(2*e*s*s) })
	return checkedValue(copysign(root, meanAnomaly), err)
}

// TrueFromParabolicMean solves Barker's equation M=D+D³/3 with D=2 sinh(asinh(3 M/2)/3), returning 2 atan(D) in radians for dimensionless M. InvalidInputError reports nonfinite M; NoValueError reports a nonfinite result.
func TrueFromParabolicMean[T Float](meanAnomaly T) (T, error) {
	err := checkFinite("mean_anomaly", meanAnomaly)
	return checkedValue(2*atan(2*sinh(asinh(3*meanAnomaly*.5)/3)), err)
}

// ParabolicMeanFromTrue returns dimensionless D(1+D²/3), D=tan(nu/2), for trueAnomaly in radians. InvalidInputError reports nonfinite input; NoValueError reports an anomaly beyond the parabola or a nonfinite result.
func ParabolicMeanFromTrue[T Float](trueAnomaly T) (T, error) {
	if err := checkFinite("true_anomaly", trueAnomaly); err != nil {
		return 0, err
	}
	a := abs(trueAnomaly)
	if a > T(math.Pi) {
		return 0, noValue("the parabola has no point at |true anomaly| >= pi")
	}
	d := tan(a * .5)
	if !isFinite(d) || d < 0 {
		return 0, noValue("the parabola has no point at |true anomaly| >= pi")
	}
	return value(copysign(d*(1+T(d*d/3)), trueAnomaly))
}

// TrueFromMean solves the elliptic, Barker, or hyperbolic equation according to e and converts to true anomaly in radians. M is radians for an ellipse and dimensionless otherwise. InvalidInputError names invalid arguments; NoConvergenceError reports iteration failure, NoValueError a nonfinite result.
func TrueFromMean[T Float](meanAnomaly, e T) (T, error) {
	if err := firstError(checkFinite("mean_anomaly", meanAnomaly), checkSpeed("e", e)); err != nil {
		return 0, err
	}
	if e == 1 {
		return TrueFromParabolicMean(meanAnomaly)
	}
	solve, convert := EccentricFromMean[T], TrueFromEccentric[T]
	if e > 1 {
		solve, convert = HyperbolicFromMean[T], TrueFromHyperbolic[T]
	}
	return composeAnomaly(meanAnomaly, e, solve, convert)
}

func composeAnomaly[T Float](x, e T, first, second func(T, T) (T, error)) (T, error) {
	v, err := first(x, e)
	if err != nil {
		return 0, err
	}
	return second(v, e)
}

func meanAndMotion[T Float](p, e, nu, mu T) (meanAnomaly, meanMotion T, err error) {
	p3 := p * p * p
	if e == 1 {
		n := 2 * sqrt(mu/p3)
		mean, parabolicErr := ParabolicMeanFromTrue(nu)
		return mean, n, firstError(parabolicErr, finiteResults(n))
	}
	q := (1 - e) * (1 + e)
	first, second := EccentricFromTrue[T], MeanFromEccentric[T]
	if e > 1 {
		q = (e - 1) * (e + 1)
		first, second = HyperbolicFromTrue[T], MeanFromHyperbolic[T]
	}
	mean, err := composeAnomaly(nu, e, first, second)
	n := sqrt(mu * q * q * q / p3)
	return mean, n, firstError(err, finiteResults(n))
}

// TimeOfFlight returns (M2-M1)/n in t, reduced to [0,period) for an ellipse. p uses L, e is dimensionless, nu1/nu2 radians, and mu L³/t². InvalidInputError checks p,e,mu,nu1,nu2 in that order; NoValueError reports an unreachable anomaly or nonfinite arithmetic.
func TimeOfFlight[T Float](p, e, nu1, nu2, mu T) (T, error) {
	if err := firstError(firstError(inputError(isFinite(p) && p > 0, "p", "must be finite and positive"), checkSpeed("e", e), inputError(isFinite(mu) && mu > 0, "mu", "must be finite and positive")), checkFinite("nu1", nu1), checkFinite("nu2", nu2)); err != nil {
		return 0, err
	}
	m1, n, err := meanAndMotion(p, e, nu1, mu)
	if err != nil {
		return 0, err
	}
	m2, _, err := meanAndMotion(p, e, nu2, mu)
	if err != nil {
		return 0, err
	}
	t := (m2 - m1) / n
	if e < 1 {
		t = wrapTurns(t, T(2*math.Pi)/n, false)
	}
	return value(t)
}

// TrueAtTime solves M=M0+n dt and returns true anomaly in (-pi,pi] radians. p uses L, dt t and mu L³/t². InvalidInputError checks p,e,mu,nu0,dt; NoValueError reports unreachable/nonfinite values and NoConvergenceError reports the Kepler iteration limit.
func TrueAtTime[T Float](p, e, nu0, dt, mu T) (T, error) {
	if err := firstError(firstError(inputError(isFinite(p) && p > 0, "p", "must be finite and positive"), checkSpeed("e", e), inputError(isFinite(mu) && mu > 0, "mu", "must be finite and positive")), checkFinite("nu0", nu0), checkFinite("dt", dt)); err != nil {
		return 0, err
	}
	m0, n, err := meanAndMotion(p, e, nu0, mu)
	if err != nil {
		return 0, err
	}
	nu, err := TrueFromMean(m0+T(n*dt), e)
	return checkedValue(wrapTurns(nu, T(2*math.Pi), true), err)
}

func wrapTurns[T Float](x, period T, principal bool) T {
	r := x - T(period*round(x/period))
	if (!principal && r < 0) || (principal && r <= -period*.5) {
		r += period
	}
	return r
}
