package orbit

import "math"

// Uncertain forms of the Kepler solvers, ported from kepler_u.rs. A solved root
// uses the implicit derivative of the equation that is solved, never a derivative
// of the iteration loop.

func eccFromMeanSpec[T Float](m, e T) smoothSpec[T] {
	return spec1([]string{"mean_anomaly", "e"}, func() (T, error) { return EccentricFromMean(m, e) },
		func(v T) []T { k := 1 - e*cos(v); return []T{1 / k, sin(v) / k} },
		func(_ T, _ []T, in Inputs[T]) *Warning { return ellWarn(e, in.StdDev[1]) })
}

func hypFromMeanSpec[T Float](m, e T) smoothSpec[T] {
	return spec1([]string{"mean_anomaly", "e"}, func() (T, error) { return HyperbolicFromMean(m, e) },
		func(v T) []T { k := e*cosh(v) - 1; return []T{1 / k, -sinh(v) / k} },
		func(_ T, _ []T, in Inputs[T]) *Warning { return hypWarn(e, in.StdDev[1]) })
}

func parabolicMeanFromTrueSpec[T Float](nu T) smoothSpec[T] {
	return spec1([]string{"true_anomaly"}, func() (T, error) { return ParabolicMeanFromTrue(nu) },
		func(T) []T { d := tan(abs(nu) * 0.5); k := 1 + d*d; return []T{k * k * 0.5} },
		func(_ T, _ []T, in Inputs[T]) *Warning {
			return warnWhen(abs(nu)+2*in.StdDev[0] >= T(math.Pi), "true_anomaly")
		})
}

// EccentricFromMeanPropagate is EccentricFromMean with a gradient and a standard deviation.
func EccentricFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(2, values, stdDev, correlation, func() smoothSpec[T] { return eccFromMeanSpec(values[0], values[1]) })
}

// EccentricFromMeanU is EccentricFromMean for measured inputs.
func EccentricFromMeanU[T Float](meanAnomaly, e Measured[T]) (Uncertain[T], error) {
	return oneU(eccFromMeanSpec(meanAnomaly.Value, e.Value), meanAnomaly, e)
}

// HyperbolicFromMeanPropagate is HyperbolicFromMean with a gradient and a standard deviation.
func HyperbolicFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(2, values, stdDev, correlation, func() smoothSpec[T] { return hypFromMeanSpec(values[0], values[1]) })
}

// HyperbolicFromMeanU is HyperbolicFromMean for measured inputs.
func HyperbolicFromMeanU[T Float](meanAnomaly, e Measured[T]) (Uncertain[T], error) {
	return oneU(hypFromMeanSpec(meanAnomaly.Value, e.Value), meanAnomaly, e)
}

// ParabolicMeanFromTruePropagate is ParabolicMeanFromTrue with a gradient and a standard deviation.
func ParabolicMeanFromTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(1, values, stdDev, correlation, func() smoothSpec[T] { return parabolicMeanFromTrueSpec(values[0]) })
}

// ParabolicMeanFromTrueU is ParabolicMeanFromTrue for a measured input.
func ParabolicMeanFromTrueU[T Float](trueAnomaly Measured[T]) (Uncertain[T], error) {
	return oneU(parabolicMeanFromTrueSpec(trueAnomaly.Value), trueAnomaly)
}

// eOne rejects e = 1, where the derivative with respect to e is not available:
// always for a Propagate call, and for a U call when e has a deviation.
func eOne[T Float](e, se T, strict bool) error {
	if e == 1 && (strict || se > 0) {
		return &UnavailableError{"the derivative with respect to e at e = 1 is not available"}
	}
	return nil
}

func eWarning[T Float](e, se T) *Warning {
	z := T(0)
	return firstWarning(nearWarning("e", e, se, &z, nil), warnWhen(se > 0 && abs(e-1) <= 2*se, "e"))
}

func jumpError() error {
	return &UnavailableError{"the output jumps by a whole period within 2 standard deviations of the nominal point"}
}

// trueSlopes returns the derivatives of the true anomaly by the mean anomaly and by e.
func trueSlopes[T Float](m, e T) (dm, de T, failure error) {
	zero2 := []T{0, 0}
	switch {
	case e < 1:
		x, err := EccentricFromMean(m, e)
		if err != nil {
			return 0, 0, err
		}
		a, err := EccentricFromMeanPropagate([]T{m, e}, zero2, nil)
		if err != nil {
			return 0, 0, err
		}
		b, err := TrueFromEccentricPropagate([]T{x, e}, zero2, nil)
		if err != nil {
			return 0, 0, err
		}
		return b.Gradient[0] * a.Gradient[0], b.Gradient[1] + b.Gradient[0]*a.Gradient[1], nil
	case e == 1:
		g, err := TrueFromParabolicMeanPropagate([]T{m}, []T{0}, nil)
		if err != nil {
			return 0, 0, err
		}
		return g.Gradient[0], 0, nil
	}
	x, err := HyperbolicFromMean(m, e)
	if err != nil {
		return 0, 0, err
	}
	a, err := HyperbolicFromMeanPropagate([]T{m, e}, zero2, nil)
	if err != nil {
		return 0, 0, err
	}
	b, err := TrueFromHyperbolicPropagate([]T{x, e}, zero2, nil)
	if err != nil {
		return 0, 0, err
	}
	return b.Gradient[0] * a.Gradient[0], b.Gradient[1] + b.Gradient[0]*a.Gradient[1], nil
}

// meanSlopes returns the mean anomaly and its derivatives by the true anomaly and by e.
func meanSlopes[T Float](nu, e T) (mean, dnu, de T, failure error) {
	zero2 := []T{0, 0}
	switch {
	case e < 1:
		x, err := EccentricFromTrue(nu, e)
		if err != nil {
			return 0, 0, 0, err
		}
		a, err := EccentricFromTruePropagate([]T{nu, e}, zero2, nil)
		if err != nil {
			return 0, 0, 0, err
		}
		b, err := MeanFromEccentricPropagate([]T{x, e}, zero2, nil)
		if err != nil {
			return 0, 0, 0, err
		}
		m, err := MeanFromEccentric(x, e)
		return m, b.Gradient[0] * a.Gradient[0], b.Gradient[1] + b.Gradient[0]*a.Gradient[1], err
	case e == 1:
		g, err := ParabolicMeanFromTruePropagate([]T{nu}, []T{0}, nil)
		if err != nil {
			return 0, 0, 0, err
		}
		m, err := ParabolicMeanFromTrue(nu)
		return m, g.Gradient[0], 0, err
	}
	x, err := HyperbolicFromTrue(nu, e)
	if err != nil {
		return 0, 0, 0, err
	}
	a, err := HyperbolicFromTruePropagate([]T{nu, e}, zero2, nil)
	if err != nil {
		return 0, 0, 0, err
	}
	b, err := MeanFromHyperbolicPropagate([]T{x, e}, zero2, nil)
	if err != nil {
		return 0, 0, 0, err
	}
	m, err := MeanFromHyperbolic(x, e)
	return m, b.Gradient[0] * a.Gradient[0], b.Gradient[1] + b.Gradient[0]*a.Gradient[1], err
}

// motion returns the mean motion and the derivatives of its logarithm by p, e and mu.
func motion[T Float](p, e, mu T) (n T, dlog [3]T) {
	p3 := p * p * p
	dp, dmu := -T(1.5)/p, 0.5/mu
	switch {
	case e < 1:
		q := (1 - e) * (1 + e)
		return sqrt(mu * q * q * q / p3), [3]T{dp, -3 * e / q, dmu}
	case e == 1:
		return 2 * sqrt(mu/p3), [3]T{dp, 0, dmu}
	}
	q := (e - 1) * (e + 1)
	return sqrt(mu * q * q * q / p3), [3]T{dp, 3 * e / q, dmu}
}

func asymptoteWarning[T Float](nu, s, e T, name string) *Warning {
	if e < 1 {
		return nil
	}
	limit := T(math.Pi)
	if e != 1 {
		limit = acos(-1 / e)
	}
	return warnWhen(abs(nu)+2*s >= limit, name)
}

func trueFromMeanSpec[T Float](m, e T, strict bool, se T) smoothSpec[T] {
	return spec1([]string{"mean_anomaly", "e"}, func() (T, error) {
		v, err := TrueFromMean(m, e)
		if err != nil {
			return 0, err
		}
		return v, eOne(e, se, strict)
	}, func(T) []T {
		gm, ge, err := trueSlopes(m, e)
		if err != nil {
			return []T{0, 0}
		}
		return []T{gm, ge}
	}, func(_ T, _ []T, in Inputs[T]) *Warning { return eWarning(e, in.StdDev[1]) })
}

// TrueFromMeanPropagate is TrueFromMean with a gradient and a standard deviation.
func TrueFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(2, values, stdDev, correlation, func() smoothSpec[T] { return trueFromMeanSpec(values[0], values[1], true, stdDev[1]) })
}

// TrueFromMeanU is TrueFromMean for measured inputs.
func TrueFromMeanU[T Float](meanAnomaly, e Measured[T]) (Uncertain[T], error) {
	return oneU(trueFromMeanSpec(meanAnomaly.Value, e.Value, false, e.StdDev), meanAnomaly, e)
}

func timeOfFlightSpec[T Float](v, std []T, corr [][]T, strict bool) smoothSpec[T] {
	p, e, nu1, nu2, mu := v[0], v[1], v[2], v[3], v[4]
	grad := func(t T) (gradient []T, rate T, failure error) {
		_, d1n, d1e, err := meanSlopes(nu1, e)
		if err != nil {
			return nil, 0, err
		}
		_, d2n, d2e, err := meanSlopes(nu2, e)
		if err != nil {
			return nil, 0, err
		}
		n, dl := motion(p, e, mu)
		return []T{-t * dl[0], (d2e-d1e)/n - t*dl[1], -d1n / n, d2n / n, -t * dl[2]}, n, nil
	}
	return spec1([]string{"p", "e", "nu1", "nu2", "mu"}, func() (T, error) {
		t, err := TimeOfFlight(p, e, nu1, nu2, mu)
		if err != nil {
			return 0, err
		}
		if eerr := eOne(e, std[1], strict); eerr != nil {
			return 0, eerr
		}
		g, n, err := grad(t)
		if err != nil {
			return 0, err
		}
		if e < 1 {
			in := Inputs[T]{StdDev: std, Correlation: corr}
			s := in.StdDevOf(g)
			if t-2*s < 0 || t+2*s >= 2*T(math.Pi)/n {
				return 0, jumpError()
			}
		}
		return t, nil
	}, func(t T) []T {
		g, _, err := grad(t)
		if err != nil {
			return nil
		}
		return g
	}, func(_ T, _ []T, in Inputs[T]) *Warning {
		z, s := T(0), in.StdDev
		return firstWarning(nearWarning("p", p, s[0], &z, nil), nearWarning("mu", mu, s[4], &z, nil), eWarning(e, s[1]),
			asymptoteWarning(nu1, s[2], e, "nu1"), asymptoteWarning(nu2, s[3], e, "nu2"))
	})
}

// TimeOfFlightPropagate is TimeOfFlight with a gradient and a standard deviation.
// Values are p, e, nu1, nu2, mu. The result is unavailable where it jumps by a whole period.
func TimeOfFlightPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(5, values, stdDev, correlation, func() smoothSpec[T] { return timeOfFlightSpec(values, stdDev, correlation, true) })
}

// TimeOfFlightU is TimeOfFlight for measured inputs.
func TimeOfFlightU[T Float](p, e, nu1, nu2, mu Measured[T]) (Uncertain[T], error) {
	m := []Measured[T]{p, e, nu1, nu2, mu}
	v, s := splitMeasured(m)
	return oneU(timeOfFlightSpec(v, s, nil, false), m...)
}

func trueAtTimeSpec[T Float](v, std []T, corr [][]T, strict bool) smoothSpec[T] {
	p, e, nu0, dt, mu := v[0], v[1], v[2], v[3], v[4]
	return spec1([]string{"p", "e", "nu0", "dt", "mu"}, func() (T, error) {
		r, err := TrueAtTime(p, e, nu0, dt, mu)
		if err != nil {
			return 0, err
		}
		if eerr := eOne(e, std[1], strict); eerr != nil {
			return 0, eerr
		}
		in := Inputs[T]{StdDev: std, Correlation: corr}
		g, err := trueAtTimeGradient(p, e, nu0, dt, mu)
		if err != nil {
			return 0, err
		}
		if e < 1 && abs(r)+2*in.StdDevOf(g) >= T(math.Pi) {
			return 0, jumpError()
		}
		return r, nil
	}, func(T) []T {
		g, err := trueAtTimeGradient(p, e, nu0, dt, mu)
		if err != nil {
			return nil
		}
		return g
	},
		func(_ T, _ []T, in Inputs[T]) *Warning {
			z, s := T(0), in.StdDev
			return firstWarning(nearWarning("p", p, s[0], &z, nil), nearWarning("mu", mu, s[4], &z, nil), eWarning(e, s[1]),
				asymptoteWarning(nu0, s[2], e, "nu0"))
		})
}

func trueAtTimeGradient[T Float](p, e, nu0, dt, mu T) ([]T, error) {
	m0, d0n, d0e, err := meanSlopes(nu0, e)
	if err != nil {
		return nil, err
	}
	n, dl := motion(p, e, mu)
	gm, ge, err := trueSlopes(m0+n*dt, e)
	if err != nil {
		return nil, err
	}
	dm := []T{n * dl[0] * dt, d0e + n*dl[1]*dt, d0n, n, n * dl[2] * dt}
	g := make([]T, 5)
	for i, x := range dm {
		g[i] = gm * x
	}
	g[1] += ge
	return g, nil
}

// TrueAtTimePropagate is TrueAtTime with a gradient and a standard deviation.
// Values are p, e, nu0, dt, mu. The result is unavailable near the wrap at plus or minus pi.
func TrueAtTimePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(5, values, stdDev, correlation, func() smoothSpec[T] { return trueAtTimeSpec(values, stdDev, correlation, true) })
}

// TrueAtTimeU is TrueAtTime for measured inputs.
func TrueAtTimeU[T Float](p, e, nu0, dt, mu Measured[T]) (Uncertain[T], error) {
	m := []Measured[T]{p, e, nu0, dt, mu}
	v, s := splitMeasured(m)
	return oneU(trueAtTimeSpec(v, s, nil, false), m...)
}
