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
		if !(next >= lo && next <= hi) {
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
			if is32[T]() {
				return T(math.MaxFloat32)
			}
			return fromF64[T](math.MaxFloat64)
		}
		return v - m
	}
}

// EccentricFromMean solves M=E-e sin E by safeguarded Newton iteration,
// retaining turns. Angles use radians; e is in [0,1). InvalidInputError names
// invalid arguments, NoConvergenceError reports the step limit, and
// NoValueError reports a nonfinite result.
func EccentricFromMean[T Float](meanAnomaly T, e T) (T, error) {
	if err := checkFinite("mean_anomaly", meanAnomaly); err != nil {
		return 0, err
	}
	if err := checkEllipticE(e); err != nil {
		return 0, err
	}
	if e == 0 {
		return value(meanAnomaly)
	}
	tau, pi := T(2*math.Pi), T(math.Pi)
	turns := round(meanAnomaly / tau)
	m := meanAnomaly - T(turns*tau)
	am := abs(m)
	root := T(0)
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
		var err error
		root, err = keplerNewton(lo, hi, resid, func(x T) T { s := sin(x * .5); return (1 - e) + T(2*e*s*s) })
		if err != nil {
			return 0, err
		}
	}
	return value(copysign(root, m) + T(turns*tau))
}

// HyperbolicFromMean solves M=e sinh H-H by safeguarded Newton iteration.
// M and H are dimensionless; e>1. InvalidInputError names invalid arguments,
// NoConvergenceError reports the step limit, and NoValueError a nonfinite result.
func HyperbolicFromMean[T Float](meanAnomaly T, e T) (T, error) {
	if err := checkFinite("mean_anomaly", meanAnomaly); err != nil {
		return 0, err
	}
	if err := checkHyperbolicE(e); err != nil {
		return 0, err
	}
	am := abs(meanAnomaly)
	if am == 0 {
		return value(meanAnomaly)
	}
	resid := keplerResidual(am, e, MeanFromHyperbolic[T])
	lo := asinh(am / e)
	hi := fmin(am/(e-1), cbrt(6*am/e))
	b := asinh(2 * am / e)
	if b < hi && resid(b) >= 0 {
		hi = b
	}
	root, err := keplerNewton(lo, hi, resid, func(x T) T { s := sinh(x * .5); return (e - 1) + T(2*e*s*s) })
	if err != nil {
		return 0, err
	}
	return value(copysign(root, meanAnomaly))
}

// TrueFromParabolicMean solves Barker's equation M=D+D³/3 with
// D=2 sinh(asinh(3 M/2)/3), returning 2 atan(D) in radians for dimensionless M.
// InvalidInputError reports nonfinite M; NoValueError reports a nonfinite result.
func TrueFromParabolicMean[T Float](meanAnomaly T) (T, error) {
	if err := checkFinite("mean_anomaly", meanAnomaly); err != nil {
		return 0, err
	}
	d := 2 * sinh(asinh(3*meanAnomaly*.5)/3)
	return value(2 * atan(d))
}

// ParabolicMeanFromTrue returns dimensionless D(1+D²/3), D=tan(nu/2),
// for trueAnomaly in radians. InvalidInputError reports nonfinite input;
// NoValueError reports an anomaly beyond the parabola or a nonfinite result.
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

// TrueFromMean solves the elliptic, Barker, or hyperbolic equation according
// to e and converts to true anomaly in radians. M is radians for an ellipse
// and dimensionless otherwise. InvalidInputError names invalid arguments;
// NoConvergenceError reports iteration failure, NoValueError a nonfinite result.
func TrueFromMean[T Float](meanAnomaly T, e T) (T, error) {
	if err := checkFinite("mean_anomaly", meanAnomaly); err != nil {
		return 0, err
	}
	if !isFinite(e) || e < 0 {
		return 0, invalid("e", "must be finite and at least 0")
	}
	if e < 1 {
		x, err := EccentricFromMean(meanAnomaly, e)
		if err != nil {
			return 0, err
		}
		return TrueFromEccentric(x, e)
	}
	if e == 1 {
		return TrueFromParabolicMean(meanAnomaly)
	}
	x, err := HyperbolicFromMean(meanAnomaly, e)
	if err != nil {
		return 0, err
	}
	return TrueFromHyperbolic(x, e)
}
func checkConic[T Float](p, e, mu T) error {
	if !isFinite(p) || p <= 0 {
		return invalid("p", "must be finite and positive")
	}
	if !isFinite(e) || e < 0 {
		return invalid("e", "must be finite and at least 0")
	}
	if !isFinite(mu) || mu <= 0 {
		return invalid("mu", "must be finite and positive")
	}
	return nil
}
func meanAndMotion[T Float](p, e, nu, mu T) (T, T, error) {
	p3 := p * p * p
	var mean, n T
	var err error
	if e < 1 {
		q := (1 - e) * (1 + e)
		var x T
		x, err = EccentricFromTrue(nu, e)
		if err == nil {
			mean, err = MeanFromEccentric(x, e)
		}
		n = sqrt(mu * q * q * q / p3)
	} else if e == 1 {
		n = 2 * sqrt(mu/p3)
		mean, err = ParabolicMeanFromTrue(nu)
	} else {
		q := (e - 1) * (e + 1)
		var x T
		x, err = HyperbolicFromTrue(nu, e)
		if err == nil {
			mean, err = MeanFromHyperbolic(x, e)
		}
		n = sqrt(mu * q * q * q / p3)
	}
	if err != nil {
		return 0, 0, err
	}
	n, err = value(n)
	return mean, n, err
}

// TimeOfFlight returns (M2-M1)/n in t, reduced to [0,period) for an ellipse.
// p uses L, e is dimensionless, nu1/nu2 radians, and mu L³/t².
// InvalidInputError checks p,e,mu,nu1,nu2 in that order; NoValueError reports
// an unreachable anomaly or nonfinite arithmetic.
func TimeOfFlight[T Float](p T, e T, nu1 T, nu2 T, mu T) (T, error) {
	if err := checkConic(p, e, mu); err != nil {
		return 0, err
	}
	if err := checkFinite("nu1", nu1); err != nil {
		return 0, err
	}
	if err := checkFinite("nu2", nu2); err != nil {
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
		period := T(2*math.Pi) / n
		r := t - T(period*round(t/period))
		if r < 0 {
			r += period
		}
		return value(r)
	}
	return value(t)
}

// TrueAtTime solves M=M0+n dt and returns true anomaly in (-pi,pi] radians.
// p uses L, dt t and mu L³/t². InvalidInputError checks p,e,mu,nu0,dt;
// NoValueError reports unreachable/nonfinite values and NoConvergenceError
// reports the Kepler iteration limit.
func TrueAtTime[T Float](p T, e T, nu0 T, dt T, mu T) (T, error) {
	if err := checkConic(p, e, mu); err != nil {
		return 0, err
	}
	if err := checkFinite("nu0", nu0); err != nil {
		return 0, err
	}
	if err := checkFinite("dt", dt); err != nil {
		return 0, err
	}
	m0, n, err := meanAndMotion(p, e, nu0, mu)
	if err != nil {
		return 0, err
	}
	nu, err := TrueFromMean(m0+T(n*dt), e)
	if err != nil {
		return 0, err
	}
	tau := T(2 * math.Pi)
	wrapped := nu - T(tau*round(nu/tau))
	if wrapped <= -T(math.Pi) {
		wrapped += tau
	}
	return value(wrapped)
}
