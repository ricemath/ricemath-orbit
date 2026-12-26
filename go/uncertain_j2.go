package orbit

import "math"

// Uncertain forms of the J2 functions, ported from j2_u.rs. A rate that is zero
// within 2 standard deviations makes a period unavailable (a pole).

// J2RatesPropagated holds the three outputs of NewJ2RatesPropagate.
type J2RatesPropagated[T Float] struct{ RaanDot, ArgpDot, MeanAnomalyDot Propagated[T] }

// J2RatesU holds the three outputs of NewJ2RatesU.
type J2RatesU[T Float] struct{ RaanDot, ArgpDot, MeanAnomalyDot Uncertain[T] }

func j2KGradient[T Float](a, e, mu, j2, r T) []T {
	_, k, _ := j2Factors(a, e, mu, j2, r)
	_, kj, _ := j2Factors(a, e, mu, 1, r)
	return []T{-(T(7) / 2) * k / a, 4 * e * k / ((1 - e) * (1 + e)), 0, k / (2 * mu), kj, 2 * k / r}
}

// j2RatesGradients returns the gradients of the three rates; inputs a, e, i, mu, j2, r_eq.
func j2RatesGradients[T Float](v []T) (raan, argp, mean []T) {
	a, e, i, mu, j2, r := v[0], v[1], v[2], v[3], v[4], v[5]
	n, k, eta := j2Factors(a, e, mu, j2, r)
	c, s := cos(i), sin(i)
	dk := j2KGradient(a, e, mu, j2, r)
	dn := []T{-(T(3) / 2) * n / a, 0, 0, n / (2 * mu), 0, 0}
	b5, b3 := (5*c*c-1)/2, (3*c*c-1)/2
	raan, argp, mean = make([]T, 6), make([]T, 6), make([]T, 6)
	for x := range raan {
		raan[x] = -c * dk[x]
		argp[x] = dk[x] * b5
		mean[x] = dn[x] + dk[x]*eta*b3
	}
	mean[1] -= k * (e / eta) * b3
	raan[2] = k * s
	argp[2] = -5 * k * c * s
	mean[2] = -3 * k * eta * c * s
	return
}

func j2InputWarning[T Float](v []T, in Inputs[T]) *Warning {
	z, one, pi := T(0), T(1), T(math.Pi)
	s := in.StdDev
	return firstWarning(nearWarning("a", v[0], s[0], &z, nil), nearWarning("e", v[1], s[1], &z, &one),
		nearWarning("i", v[2], s[2], &z, &pi), nearWarning("mu", v[3], s[3], &z, nil), nearWarning("r_eq", v[5], s[5], &z, nil))
}

var j2Names = []string{"a", "e", "i", "mu", "j2", "r_eq"}

func j2RatesSpec[T Float](v []T) smoothSpec[T] {
	return smoothSpec[T]{
		names: j2Names,
		plain: func() ([]T, error) {
			r, err := NewJ2Rates(v[0], v[1], v[2], v[3], v[4], v[5])
			return []T{r.RaanDot, r.ArgpDot, r.MeanAnomalyDot}, err
		},
		grads:   func([]T) [][]T { a, b, c := j2RatesGradients(v); return [][]T{a, b, c} },
		warning: func(_ []T, _ [][]T, in Inputs[T]) *Warning { return j2InputWarning(v, in) },
	}
}

// NewJ2RatesPropagate is NewJ2Rates with a gradient and a standard deviation for each rate.
// Values are a, e, i, mu, j2, r_eq.
func NewJ2RatesPropagate[T Float](values, stdDev []T, correlation [][]T) (J2RatesPropagated[T], error) {
	if len(values) != 6 || len(stdDev) != 6 {
		return J2RatesPropagated[T]{}, invalid("inputs", "lengths differ")
	}
	r, err := smoothRun(j2RatesSpec(values), values, stdDev, correlation, false)
	if r == nil {
		return J2RatesPropagated[T]{}, err
	}
	return J2RatesPropagated[T]{r[0], r[1], r[2]}, nil
}

// NewJ2RatesU is NewJ2Rates for measured inputs.
func NewJ2RatesU[T Float](a, e, i, mu, j2, rEq Measured[T]) (J2RatesU[T], error) {
	m := []Measured[T]{a, e, i, mu, j2, rEq}
	v, s := splitMeasured(m)
	r, err := smoothRun(j2RatesSpec(v), v, s, nil, true)
	if r == nil {
		return J2RatesU[T]{}, err
	}
	return J2RatesU[T]{r[0].Output, r[1].Output, r[2].Output}, nil
}

func splitMeasured[T Float](m []Measured[T]) (v, s []T) {
	v, s = make([]T, len(m)), make([]T, len(m))
	for i, x := range m {
		v[i], s[i] = x.Value, x.StdDev
	}
	return
}

// periodSpec: kind 0 is the nodal period, 1 the apsidal period.
func periodSpec[T Float](v, std []T, corr [][]T, apsidal bool) smoothSpec[T] {
	plainFn := NodalPeriod[T]
	if apsidal {
		plainFn = ApsidalPeriod[T]
	}
	rateAndGradient := func() (T, []T) {
		r, err := NewJ2Rates(v[0], v[1], v[2], v[3], v[4], v[5])
		if err != nil {
			r = J2Rates[T]{}
		}
		_, argp, mean := j2RatesGradients(v)
		if apsidal {
			return r.ArgpDot, argp
		}
		g := make([]T, 6)
		for i := range g {
			g[i] = argp[i] + mean[i]
		}
		return r.MeanAnomalyDot + r.ArgpDot, g
	}
	sp := spec1(j2Names, func() (T, error) {
		p, err := plainFn(v[0], v[1], v[2], v[3], v[4], v[5])
		if err != nil {
			return 0, err
		}
		rate, g := rateAndGradient()
		in := Inputs[T]{StdDev: std, Correlation: corr}
		if s := in.StdDevOf(g); s > 0 && abs(rate) <= 2*s {
			return 0, &UnavailableError{"the rate is zero within 2 standard deviations: the period has a pole"}
		}
		return p, nil
	}, func(p T) []T {
		rate, g := rateAndGradient()
		f := -p / rate
		for i := range g {
			g[i] *= f
		}
		return g
	}, func(_ T, _ []T, in Inputs[T]) *Warning { return j2InputWarning(v, in) })
	return sp
}

// NodalPeriodPropagate is NodalPeriod with a gradient and a standard deviation.
func NodalPeriodPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(6, values, stdDev, correlation, func() smoothSpec[T] { return periodSpec(values, stdDev, correlation, false) })
}

// NodalPeriodU is NodalPeriod for measured inputs.
func NodalPeriodU[T Float](a, e, i, mu, j2, rEq Measured[T]) (Uncertain[T], error) {
	m := []Measured[T]{a, e, i, mu, j2, rEq}
	v, s := splitMeasured(m)
	return oneU(periodSpec(v, s, nil, false), m...)
}

// ApsidalPeriodPropagate is ApsidalPeriod with a gradient and a standard deviation.
func ApsidalPeriodPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(6, values, stdDev, correlation, func() smoothSpec[T] { return periodSpec(values, stdDev, correlation, true) })
}

// ApsidalPeriodU is ApsidalPeriod for measured inputs.
func ApsidalPeriodU[T Float](a, e, i, mu, j2, rEq Measured[T]) (Uncertain[T], error) {
	m := []Measured[T]{a, e, i, mu, j2, rEq}
	v, s := splitMeasured(m)
	return oneU(periodSpec(v, s, nil, true), m...)
}

// sunInclinationDc returns c = -raan/K and its gradient; inputs a, e, raan_dot, mu, j2, r_eq.
func sunInclinationDc[T Float](v []T) (c T, grad []T) {
	_, k, _ := j2Factors(v[0], v[1], v[3], v[4], v[5])
	c = -v[2] / k
	dk := j2KGradient(v[0], v[1], v[3], v[4], v[5])
	grad = make([]T, 6)
	for i := range grad {
		if i == 2 {
			grad[i] = -1 / k
		} else {
			grad[i] = -c * dk[i] / k
		}
	}
	return c, grad
}

func sunInclinationSpec[T Float](v []T) smoothSpec[T] {
	names := []string{"a", "e", "raan_dot", "mu", "j2", "r_eq"}
	return spec1(names, func() (T, error) { return SunSynchronousInclination(v[0], v[1], v[2], v[3], v[4], v[5]) },
		func(T) []T {
			c, dc := sunInclinationDc(v)
			sinI := sqrt((1 - c) * (1 + c))
			g := make([]T, 6)
			for i := range g {
				g[i] = -dc[i] / sinI
			}
			return g
		},
		func(_ T, _ []T, in Inputs[T]) *Warning {
			z, one := T(0), T(1)
			s := in.StdDev
			w := firstWarning(nearWarning("a", v[0], s[0], &z, nil), nearWarning("e", v[1], s[1], &z, &one),
				nearWarning("mu", v[3], s[3], &z, nil), nearWarning("r_eq", v[5], s[5], &z, nil))
			if w == nil {
				c, dc := sunInclinationDc(v)
				w = warnWhen(abs(c)+2*in.StdDevOf(dc) >= 1, "raan_dot")
			}
			return w
		})
}

// SunSynchronousInclinationPropagate is SunSynchronousInclination with a gradient and a
// standard deviation. Values are a, e, raan_dot, mu, j2, r_eq.
func SunSynchronousInclinationPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(6, values, stdDev, correlation, func() smoothSpec[T] { return sunInclinationSpec(values) })
}

// SunSynchronousInclinationU is SunSynchronousInclination for measured inputs.
func SunSynchronousInclinationU[T Float](a, e, raanDot, mu, j2, rEq Measured[T]) (Uncertain[T], error) {
	m := []Measured[T]{a, e, raanDot, mu, j2, rEq}
	v, _ := splitMeasured(m)
	return oneU(sunInclinationSpec(v), m...)
}

func sunAxisSpec[T Float](v []T) smoothSpec[T] {
	e, i, raan, mu, j2, r := v[0], v[1], v[2], v[3], v[4], v[5]
	names := []string{"e", "i", "raan_dot", "mu", "j2", "r_eq"}
	return spec1(names, func() (T, error) { return SunSynchronousSemiMajorAxis(e, i, raan, mu, j2, r) },
		func(p T) []T {
			f := p * 2 / 7
			eta2 := (1 - e) * (1 + e)
			c, s := cos(i), sin(i)
			return []T{f * 4 * e / eta2, -f * s / c, -f / raan, f / (2 * mu), f / j2, f * 2 / r}
		},
		func(_ T, _ []T, in Inputs[T]) *Warning {
			z, one, pi := T(0), T(1), T(math.Pi)
			s := in.StdDev
			raanNear := abs(raan) <= 2*s[2]
			name := "j2"
			if raanNear {
				name = "raan_dot"
			}
			return firstWarning(nearWarning("e", e, s[0], &z, &one), nearWarning("i", i, s[1], &z, &pi),
				nearWarning("mu", mu, s[3], &z, nil), nearWarning("r_eq", r, s[5], &z, nil),
				warnWhen(abs(cos(i)) <= 2*abs(sin(i))*s[1], "i"),
				warnWhen(raanNear || abs(j2) <= 2*s[4], name))
		})
}

// SunSynchronousSemiMajorAxisPropagate is SunSynchronousSemiMajorAxis with a gradient and a
// standard deviation. Values are e, i, raan_dot, mu, j2, r_eq.
func SunSynchronousSemiMajorAxisPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(6, values, stdDev, correlation, func() smoothSpec[T] { return sunAxisSpec(values) })
}

// SunSynchronousSemiMajorAxisU is SunSynchronousSemiMajorAxis for measured inputs.
func SunSynchronousSemiMajorAxisU[T Float](e, i, raanDot, mu, j2, rEq Measured[T]) (Uncertain[T], error) {
	m := []Measured[T]{e, i, raanDot, mu, j2, rEq}
	v, _ := splitMeasured(m)
	return oneU(sunAxisSpec(v), m...)
}
