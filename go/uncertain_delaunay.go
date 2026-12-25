package orbit

// Uncertain forms of ClassicalToDelaunay and DelaunayToClassical, ported from
// conic_u.rs of the Rust crate.

import "math"

func (a dual[T]) atan2(x dual[T]) dual[T] {
	n := x.v*x.v + a.v*a.v
	g := make([]T, len(a.g))
	for i := range g {
		g[i] = (x.v*a.g[i] - a.v*x.g[i]) / n
	}
	return dual[T]{atan2(a.v, x.v), g}
}

// DelaunayPropagated holds the six outputs of ClassicalToDelaunayPropagate, each with its gradient.
type DelaunayPropagated[T Float] struct{ BigL, BigG, BigH, L, G, H Propagated[T] }

// DelaunayU holds the six outputs of ClassicalToDelaunayU.
type DelaunayU[T Float] struct{ BigL, BigG, BigH, L, G, H Uncertain[T] }

// ClassicalPropagated holds the six outputs of DelaunayToClassicalPropagate, each with its gradient.
type ClassicalPropagated[T Float] struct{ P, E, I, Raan, Argp, Nu Propagated[T] }

// ClassicalU holds the six outputs of DelaunayToClassicalU.
type ClassicalU[T Float] struct{ P, E, I, Raan, Argp, Nu Uncertain[T] }

func delaunaySpec[T Float](v []T) smoothSpec[T] {
	p, e, i, raan, argp, nu, mu := v[0], v[1], v[2], v[3], v[4], v[5], v[6]
	return smoothSpec[T]{
		names: []string{"p", "e", "i", "raan", "argp", "nu", "mu"},
		plain: func() ([]T, error) {
			d, err := ClassicalToDelaunay(Classical[T]{P: p, E: e, I: i, Raan: raan, Argp: argp, Nu: nu}, mu)
			return []T{d.BigL, d.BigG, d.BigH, d.L, d.G, d.H}, err
		},
		grads: func([]T) [][]T {
			dp, de, di, dn, dm := dvar(7, 0, p), dvar(7, 1, e), dvar(7, 2, i), dvar(7, 5, nu), dvar(7, 6, mu)
			bigG := dm.sqrt().mul(dp.sqrt())
			bigL := bigG.div(de.oneMinus().mul(de.addC(1)).sqrt())
			bigH := bigG.mul(di.cos())
			_, gn, ge, err := meanSlopes(nu, e)
			if err != nil {
				nan := T(math.NaN())
				gn, ge = nan, nan
			}
			l := dn.mulC(gn).add(de.mulC(ge))
			return [][]T{bigL.g, bigG.g, bigH.g, l.g, dvar(7, 4, argp).g, dvar(7, 3, raan).g}
		},
		warning: func(_ []T, _ [][]T, in Inputs[T]) *Warning {
			z, one, pi := T(0), T(1), T(math.Pi)
			return firstWarning(
				nearWarning("e", e, in.StdDev[1], &z, &one),
				nearWarning("i", i, in.StdDev[2], &z, nil),
				warnWhen(i+2*in.StdDev[2] > pi, "i"),
			)
		},
	}
}

// ClassicalToDelaunayPropagate is ClassicalToDelaunay with a gradient and a standard
// deviation for each output. values and stdDev are in the order p, e, i, raan,
// argp, nu, mu; correlation may be nil.
func ClassicalToDelaunayPropagate[T Float](values, stdDev []T, correlation [][]T) (DelaunayPropagated[T], error) {
	if len(values) != 7 || len(stdDev) != 7 {
		return DelaunayPropagated[T]{}, invalid("inputs", "lengths differ")
	}
	r, err := smoothRun(delaunaySpec(values), values, stdDev, correlation, false)
	if r == nil {
		return DelaunayPropagated[T]{}, err
	}
	return DelaunayPropagated[T]{r[0], r[1], r[2], r[3], r[4], r[5]}, nil
}

// ClassicalToDelaunayU is ClassicalToDelaunay for measured inputs.
func ClassicalToDelaunayU[T Float](p, e, i, raan, argp, nu, mu Measured[T]) (DelaunayU[T], error) {
	v, s := split([]Measured[T]{p, e, i, raan, argp, nu, mu})
	r, err := smoothRun(delaunaySpec(v), v, s, nil, true)
	if r == nil {
		return DelaunayU[T]{}, err
	}
	return DelaunayU[T]{r[0].Output, r[1].Output, r[2].Output, r[3].Output, r[4].Output, r[5].Output}, nil
}

func split[T Float](m []Measured[T]) (values, std []T) {
	values, std = make([]T, len(m)), make([]T, len(m))
	for k, x := range m {
		values[k], std[k] = x.Value, x.StdDev
	}
	return values, std
}

func delaunayInverseSpec[T Float](v []T) smoothSpec[T] {
	bigL, bigG, bigH, l, g, h, mu := v[0], v[1], v[2], v[3], v[4], v[5], v[6]
	return smoothSpec[T]{
		names: []string{"big_l", "big_g", "big_h", "l", "g", "h", "mu"},
		plain: func() ([]T, error) {
			c, err := DelaunayToClassical(Delaunay[T]{BigL: bigL, BigG: bigG, BigH: bigH, L: l, G: g, H: h}, mu)
			return []T{c.P, c.E, c.I, c.Raan, c.Argp, c.Nu}, err
		},
		grads: func(pv []T) [][]T {
			dl, dg, dh, dm := dvar(7, 0, bigL), dvar(7, 1, bigG), dvar(7, 2, bigH), dvar(7, 6, mu)
			ratio := dg.div(dl)
			e := dl.sub(dg).div(dl).sqrt().mul(ratio.addC(1).sqrt())
			rootP := dg.div(dm.sqrt())
			p := rootP.mul(rootP)
			cosine := dh.div(dg)
			sine := dg.sub(dh.absolute()).div(dg).sqrt().mul(cosine.absolute().addC(1).sqrt())
			incl := sine.atan2(cosine)
			gl, ge, err := trueSlopes(l, pv[1])
			if err != nil {
				nan := T(math.NaN())
				gl, ge = nan, nan
			}
			nu := dvar(7, 3, l).mulC(gl).add(e.mulC(ge))
			return [][]T{p.g, e.g, incl.g, dvar(7, 5, h).g, dvar(7, 4, g).g, nu.g}
		},
		warning: func(_ []T, _ [][]T, in Inputs[T]) *Warning {
			z := T(0)
			ratio := bigG / bigL
			cosine := bigH / bigG
			dl, dg, dh := dvar(7, 0, bigL), dvar(7, 1, bigG), dvar(7, 2, bigH)
			sdRatio := in.StdDevOf(dg.div(dl).g)
			sdCos := in.StdDevOf(dh.div(dg).g)
			return firstWarning(
				warnWhen(ratio+2*sdRatio >= 1, "big_g"),
				warnWhen(abs(cosine)+2*sdCos >= 1, "big_h"),
				nearWarning("big_l", bigL, in.StdDev[0], &z, nil),
				nearWarning("big_g", bigG, in.StdDev[1], &z, nil),
			)
		},
	}
}

// DelaunayToClassicalPropagate is DelaunayToClassical with a gradient and a standard
// deviation for each output. values and stdDev are in the order big_l, big_g,
// big_h, l, g, h, mu; correlation may be nil.
func DelaunayToClassicalPropagate[T Float](values, stdDev []T, correlation [][]T) (ClassicalPropagated[T], error) {
	if len(values) != 7 || len(stdDev) != 7 {
		return ClassicalPropagated[T]{}, invalid("inputs", "lengths differ")
	}
	r, err := smoothRun(delaunayInverseSpec(values), values, stdDev, correlation, false)
	if r == nil {
		return ClassicalPropagated[T]{}, err
	}
	return ClassicalPropagated[T]{r[0], r[1], r[2], r[3], r[4], r[5]}, nil
}

// DelaunayToClassicalU is DelaunayToClassical for measured inputs.
func DelaunayToClassicalU[T Float](bigL, bigG, bigH, l, g, h, mu Measured[T]) (ClassicalU[T], error) {
	v, s := split([]Measured[T]{bigL, bigG, bigH, l, g, h, mu})
	r, err := smoothRun(delaunayInverseSpec(v), v, s, nil, true)
	if r == nil {
		return ClassicalU[T]{}, err
	}
	return ClassicalU[T]{r[0].Output, r[1].Output, r[2].Output, r[3].Output, r[4].Output, r[5].Output}, nil
}
