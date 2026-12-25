package orbit

// Uncertain forms of ClassicalToEquinoctial and EquinoctialToClassical, ported from
// equinoctial_u.rs of the Rust crate. The gradient is the exact derivative by
// forward-mode dual numbers.

import "math"

// EquinoctialPropagated holds the six outputs of ClassicalToEquinoctialPropagate, each with its gradient.
type EquinoctialPropagated[T Float] struct{ P, F, G, H, K, L Propagated[T] }

// EquinoctialU holds the six outputs of ClassicalToEquinoctialU.
type EquinoctialU[T Float] struct{ P, F, G, H, K, L Uncertain[T] }

func toEquinoctialSpec[T Float](v []T) smoothSpec[T] {
	p, e, i, raan, argp, nu := v[0], v[1], v[2], v[3], v[4], v[5]
	return smoothSpec[T]{
		names: []string{"p", "e", "i", "raan", "argp", "nu"},
		plain: func() ([]T, error) {
			q, err := ClassicalToEquinoctial(Classical[T]{P: p, E: e, I: i, Raan: raan, Argp: argp, Nu: nu})
			return []T{q.P, q.F, q.G, q.H, q.K, q.L}, err
		},
		grads: func([]T) [][]T {
			dp, de, di, dr, da, dn := dvar(6, 0, p), dvar(6, 1, e), dvar(6, 2, i), dvar(6, 3, raan), dvar(6, 4, argp), dvar(6, 5, nu)
			half := di.mulC(0.5)
			t := half.sin().div(half.cos())
			lp := da.add(dr)
			return [][]T{dp.g, de.mul(lp.cos()).g, de.mul(lp.sin()).g, t.mul(dr.cos()).g, t.mul(dr.sin()).g, dr.add(da).add(dn).g}
		},
		// The retrograde pole i = pi has an infinite tan(i/2); e = 0 and p = 0 are range ends.
		warning: func(_ []T, _ [][]T, in Inputs[T]) *Warning {
			z, pi := T(0), T(math.Pi)
			return firstWarning(
				nearWarning("i", i, in.StdDev[2], &z, &pi),
				nearWarning("e", e, in.StdDev[1], &z, nil),
				nearWarning("p", p, in.StdDev[0], &z, nil),
			)
		},
	}
}

// ClassicalToEquinoctialPropagate is ClassicalToEquinoctial with a gradient and a standard
// deviation for each output. values and stdDev are in the order p, e, i, raan, argp, nu;
// correlation may be nil.
func ClassicalToEquinoctialPropagate[T Float](values, stdDev []T, correlation [][]T) (EquinoctialPropagated[T], error) {
	if len(values) != 6 || len(stdDev) != 6 {
		return EquinoctialPropagated[T]{}, invalid("inputs", "lengths differ")
	}
	r, err := smoothRun(toEquinoctialSpec(values), values, stdDev, correlation, false)
	if r == nil {
		return EquinoctialPropagated[T]{}, err
	}
	return EquinoctialPropagated[T]{r[0], r[1], r[2], r[3], r[4], r[5]}, nil
}

// ClassicalToEquinoctialU is ClassicalToEquinoctial for measured inputs.
func ClassicalToEquinoctialU[T Float](p, e, i, raan, argp, nu Measured[T]) (EquinoctialU[T], error) {
	v, s := split([]Measured[T]{p, e, i, raan, argp, nu})
	r, err := smoothRun(toEquinoctialSpec(v), v, s, nil, true)
	if r == nil {
		return EquinoctialU[T]{}, err
	}
	return EquinoctialU[T]{r[0].Output, r[1].Output, r[2].Output, r[3].Output, r[4].Output, r[5].Output}, nil
}

func toClassicalSpec[T Float](v []T) smoothSpec[T] {
	p, f, g, h, k, l := v[0], v[1], v[2], v[3], v[4], v[5]
	return smoothSpec[T]{
		names: []string{"p", "f", "g", "h", "k", "l"},
		plain: func() ([]T, error) {
			c, err := EquinoctialToClassical(Equinoctial[T]{P: p, F: f, G: g, H: h, K: k, L: l})
			return []T{c.P, c.E, c.I, c.Raan, c.Argp, c.Nu}, err
		},
		grads: func([]T) [][]T {
			dp, df, dg, dh, dk, dl := dvar(6, 0, p), dvar(6, 1, f), dvar(6, 2, g), dvar(6, 3, h), dvar(6, 4, k), dvar(6, 5, l)
			e := df.hypot(dg)
			t := dh.hypot(dk)
			// The derivative is taken at the nominal point; it has no value at f = g = 0 or h = k = 0.
			incl := t.atan2(t.c(1)).mulC(2)
			raan := dk.atan2(dh)
			lp := dg.atan2(df)
			return [][]T{dp.g, e.g, incl.g, raan.g, lp.sub(raan).g, dl.sub(lp).g}
		},
		warning: func(_ []T, _ [][]T, in Inputs[T]) *Warning {
			z := T(0)
			se, st := hypot(in.StdDev[1], in.StdDev[2]), hypot(in.StdDev[3], in.StdDev[4])
			return firstWarning(
				warnWhen(se > 0 && hypot(f, g) <= 2*se, "f"),
				warnWhen(st > 0 && hypot(h, k) <= 2*st, "h"),
				nearWarning("p", p, in.StdDev[0], &z, nil),
			)
		},
	}
}

// unavailable replaces an output that lies within 2 standard deviations of a wrap seam.
func unavailable[T Float](r Propagated[T], edge T) Propagated[T] {
	if r.Output.Err == nil && r.Output.StdDev > 0 && edge <= 2*r.Output.StdDev {
		nan := T(math.NaN())
		err := &UnavailableError{"the output jumps by a whole turn within 2 standard deviations of the nominal point"}
		return Propagated[T]{Output: Uncertain[T]{Value: nan, StdDev: nan, Err: err}, Gradient: r.Gradient}
	}
	return r
}

func toClassicalRun[T Float](v, s []T, corr [][]T, mask bool) (ClassicalPropagated[T], error) {
	r, err := smoothRun(toClassicalSpec(v), v, s, corr, mask)
	if r == nil {
		return ClassicalPropagated[T]{}, err
	}
	tau := 2 * T(math.Pi)
	turn := func(x Propagated[T]) Propagated[T] { return unavailable(x, fmin(x.Output.Value, tau-x.Output.Value)) }
	half := func(x Propagated[T]) Propagated[T] { return unavailable(x, T(math.Pi)-abs(x.Output.Value)) }
	return ClassicalPropagated[T]{r[0], r[1], r[2], turn(r[3]), turn(r[4]), half(r[5])}, nil
}

// EquinoctialToClassicalPropagate is EquinoctialToClassical with a gradient and a standard
// deviation for each output. values and stdDev are in the order p, f, g, h, k, l; correlation
// may be nil. raan and argp are wrapped into [0, 2 pi) and nu into (-pi, pi]: within 2 standard
// deviations of a wrap the output is unavailable.
func EquinoctialToClassicalPropagate[T Float](values, stdDev []T, correlation [][]T) (ClassicalPropagated[T], error) {
	if len(values) != 6 || len(stdDev) != 6 {
		return ClassicalPropagated[T]{}, invalid("inputs", "lengths differ")
	}
	return toClassicalRun(values, stdDev, correlation, false)
}

// EquinoctialToClassicalU is EquinoctialToClassical for measured inputs.
func EquinoctialToClassicalU[T Float](p, f, g, h, k, l Measured[T]) (ClassicalU[T], error) {
	v, s := split([]Measured[T]{p, f, g, h, k, l})
	r, err := toClassicalRun(v, s, nil, true)
	if err != nil {
		return ClassicalU[T]{}, err
	}
	return ClassicalU[T]{r.P.Output, r.E.Output, r.I.Output, r.Raan.Output, r.Argp.Output, r.Nu.Output}, nil
}
