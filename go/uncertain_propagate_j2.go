package orbit

// Uncertain forms of PropagateJ2Secular, ported from propagate_u.rs of the Rust crate.

import "math"

func propagateJ2Spec[T Float](v []T) smoothSpec[T] {
	p, e, i, raan, argp, nu, dt, mu, j2, rEq := v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]
	return smoothSpec[T]{
		names: []string{"p", "e", "i", "raan", "argp", "nu", "dt", "mu", "j2", "r_eq"},
		plain: func() ([]T, error) {
			c, err := PropagateJ2Secular(Classical[T]{P: p, E: e, I: i, Raan: raan, Argp: argp, Nu: nu}, dt, mu, j2, rEq)
			return []T{c.P, c.E, c.I, c.Raan, c.Argp, c.Nu}, err
		},
		grads: func(pv []T) [][]T {
			nan := T(math.NaN())
			fail := make([][]T, 6)
			for k := range fail {
				fail[k] = []T{nan, nan, nan, nan, nan, nan, nan, nan, nan, nan}
			}
			dp, de, di := dvar(10, 0, p), dvar(10, 1, e), dvar(10, 2, i)
			draan, dargp, dnu, ddt := dvar(10, 3, raan), dvar(10, 4, argp), dvar(10, 5, nu), dvar(10, 6, dt)
			dm, dj2, dreq := dvar(10, 7, mu), dvar(10, 8, j2), dvar(10, 9, rEq)
			aVal := p / ((1 - e) * (1 + e))
			a := dp.div(de.oneMinus().mul(de.addC(1)))
			vars := []dual[T]{a, de, di, dm, dj2, dreq}
			gr, ga, gm := j2RatesGradients([]T{aVal, e, i, mu, j2, rEq})
			rates, err := NewJ2Rates(aVal, e, i, mu, j2, rEq)
			if err != nil {
				return fail
			}
			lin := func(g []T, rate T) dual[T] {
				s := dconst(10, rate)
				for k, c := range g {
					for x := range s.g {
						s.g[x] += c * vars[k].g[x]
					}
				}
				return s
			}
			raan1 := draan.add(lin(gr, rates.RaanDot).mul(ddt))
			argp1 := dargp.add(lin(ga, rates.ArgpDot).mul(ddt))
			_, gn, ge, err := meanSlopes(nu, e)
			if err != nil {
				return fail
			}
			mean1 := dnu.mulC(gn).add(de.mulC(ge)).add(lin(gm, rates.MeanAnomalyDot).mul(ddt))
			// The wrapped mean anomaly after the step, found from the plain true anomaly.
			m1, _, _, err := meanSlopes(pv[5], e)
			if err != nil {
				return fail
			}
			gl, ge2, err := trueSlopes(m1, e)
			if err != nil {
				return fail
			}
			nu1 := mean1.mulC(gl).add(de.mulC(ge2))
			return [][]T{dp.g, de.g, di.g, raan1.g, argp1.g, nu1.g}
		},
		warning: func(_ []T, _ [][]T, in Inputs[T]) *Warning {
			z, one, pi := T(0), T(1), T(math.Pi)
			s := in.StdDev
			return firstWarning(
				nearWarning("e", e, s[1], &z, &one),
				nearWarning("i", i, s[2], &z, nil),
				warnWhen(i+2*s[2] > pi, "i"),
				nearWarning("p", p, s[0], &z, nil),
				nearWarning("mu", mu, s[7], &z, nil),
				nearWarning("r_eq", rEq, s[9], &z, nil),
			)
		},
	}
}

// propagateJ2Wrap marks an element that lies within 2 standard deviations of its wrap as unavailable.
func propagateJ2Wrap[T Float](r []Propagated[T], in Inputs[T]) {
	tau, pi := 2*T(math.Pi), T(math.Pi)
	dist := map[int]T{3: fmin(r[3].Output.Value, tau-r[3].Output.Value), 4: fmin(r[4].Output.Value, tau-r[4].Output.Value), 5: pi - abs(r[5].Output.Value)}
	for k, d := range dist {
		if r[k].Output.Err != nil {
			continue
		}
		sd := in.StdDevOf(r[k].Gradient)
		if sd > 0 && d <= 2*sd {
			nan := T(math.NaN())
			r[k] = Propagated[T]{Output: Uncertain[T]{Value: nan, StdDev: nan, Err: &UnavailableError{"the output jumps by a whole turn within 2 standard deviations of the nominal point"}}, Gradient: r[k].Gradient}
		}
	}
}

// PropagateJ2SecularPropagate is PropagateJ2Secular with a gradient and a standard
// deviation for each element. values and stdDev are in the order p, e, i, raan, argp,
// nu, dt, mu, j2, r_eq. An element within 2 standard deviations of its wrap is unavailable.
func PropagateJ2SecularPropagate[T Float](values, stdDev []T, correlation [][]T) (ClassicalPropagated[T], error) {
	if len(values) != 10 || len(stdDev) != 10 {
		return ClassicalPropagated[T]{}, invalid("inputs", "lengths differ")
	}
	sp := propagateJ2Spec(values)
	r, err := smoothRun(sp, values, stdDev, correlation, false)
	if r == nil {
		return ClassicalPropagated[T]{}, err
	}
	propagateJ2Wrap(r, Inputs[T]{Names: sp.names, Values: values, StdDev: stdDev, Correlation: correlation})
	return ClassicalPropagated[T]{r[0], r[1], r[2], r[3], r[4], r[5]}, nil
}

// PropagateJ2SecularU is PropagateJ2Secular for measured inputs.
func PropagateJ2SecularU[T Float](p, e, i, raan, argp, nu, dt, mu, j2, rEq Measured[T]) (ClassicalU[T], error) {
	v, s := split([]Measured[T]{p, e, i, raan, argp, nu, dt, mu, j2, rEq})
	sp := propagateJ2Spec(v)
	r, err := smoothRun(sp, v, s, nil, true)
	if r == nil {
		return ClassicalU[T]{}, err
	}
	propagateJ2Wrap(r, Inputs[T]{Names: sp.names, Values: v, StdDev: s})
	return ClassicalU[T]{r[0].Output, r[1].Output, r[2].Output, r[3].Output, r[4].Output, r[5].Output}, nil
}
