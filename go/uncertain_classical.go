package orbit

// Uncertain forms of TrueAtRadius and ClassicalToState, ported from conic_u.rs
// and classical_u.rs of the Rust crate. The value is the plain result; the
// gradient is the exact derivative by forward-mode dual numbers.

import "math"

func (a dual[T]) cos() dual[T] { return a.chain(cos(a.v), -sin(a.v)) }

func (a dual[T]) acos() dual[T] {
	s := sqrt(1 - a.v*a.v)
	return a.chain(acos(a.v), -1/s)
}

func trueAtRadiusSpec[T Float](v []T) smoothSpec[T] {
	p, e, r := v[0], v[1], v[2]
	cosine := func() dual[T] {
		dp, de, dr := dvar(3, 0, p), dvar(3, 1, e), dvar(3, 2, r)
		return dp.div(dr).sub(dp.c(1)).div(de)
	}
	return spec1([]string{"p", "e", "r"}, func() (T, error) { return TrueAtRadius(p, e, r) }, func(T) []T {
		return cosine().acos().g
	}, func(_ T, _ []T, in Inputs[T]) *Warning {
		c := cosine()
		// The slope of acos is infinite at cosine = +/-1: the edge of the reachable radii.
		if w := warnWhen(abs(c.v)+2*in.StdDevOf(c.g) >= 1, "r"); w != nil {
			return w
		}
		return above0("e", e, in.StdDev[1])
	})
}

// TrueAtRadiusPropagate is TrueAtRadius with a gradient and a standard deviation.
// values and stdDev are in the plain-call order (p, e, r); correlation may be nil.
func TrueAtRadiusPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 3 || len(stdDev) != 3 {
		return Propagated[T]{}, invalid("inputs", "lengths differ")
	}
	return one1(trueAtRadiusSpec(values), values, stdDev, correlation)
}

// TrueAtRadiusU is TrueAtRadius for measured inputs.
func TrueAtRadiusU[T Float](p, e, r Measured[T]) (Uncertain[T], error) {
	return oneU(trueAtRadiusSpec([]T{p.Value, e.Value, r.Value}), p, e, r)
}

// StatePropagated holds the six outputs of ClassicalToStatePropagate, each with its gradient.
type StatePropagated[T Float] struct{ R, V [3]Propagated[T] }

// StateU holds the six outputs of ClassicalToStateU.
type StateU[T Float] struct{ R, V [3]Uncertain[T] }

func classicalStateSpec[T Float](v []T) smoothSpec[T] {
	p, e, i, raan, argp, nu, mu := v[0], v[1], v[2], v[3], v[4], v[5], v[6]
	return smoothSpec[T]{
		names: []string{"p", "e", "i", "raan", "argp", "nu", "mu"},
		plain: func() ([]T, error) {
			s, err := ClassicalToState(Classical[T]{P: p, E: e, I: i, Raan: raan, Argp: argp, Nu: nu}, mu)
			return []T{s.R[0], s.R[1], s.R[2], s.V[0], s.V[1], s.V[2]}, err
		},
		grads: func([]T) [][]T {
			dp, de, di, dr := dvar(7, 0, p), dvar(7, 1, e), dvar(7, 2, i), dvar(7, 3, raan)
			da, dn, dm := dvar(7, 4, argp), dvar(7, 5, nu), dvar(7, 6, mu)
			d := dp.c(1).add(de.mul(dn.cos()))
			u := da.add(dn)
			co, so, cu, su, ci, si := dr.cos(), dr.sin(), u.cos(), u.sin(), di.cos(), di.sin()
			radial := []dual[T]{
				co.mul(cu).sub(so.mul(su).mul(ci)),
				so.mul(cu).add(co.mul(su).mul(ci)),
				su.mul(si),
			}
			transverse := []dual[T]{
				co.mul(su).neg().sub(so.mul(cu).mul(ci)),
				so.mul(su).neg().add(co.mul(cu).mul(ci)),
				cu.mul(si),
			}
			k := dm.div(dp).sqrt()
			a := dp.div(d)
			b := k.mul(de).mul(dn.sin())
			w := k.mul(d)
			out := make([][]T, 6)
			for j := 0; j < 3; j++ {
				out[j] = a.mul(radial[j]).g
				out[3+j] = b.mul(radial[j]).add(w.mul(transverse[j])).g
			}
			return out
		},
		warning: func(_ []T, _ [][]T, in Inputs[T]) *Warning {
			// The conic point d = 0, the range of e and of i.
			sd := abs(cos(nu)*in.StdDev[1]) + abs(e*sin(nu)*in.StdDev[5])
			z, pi := T(0), T(math.Pi)
			return firstWarning(
				warnWhen(1+e*cos(nu)-2*sd <= 0, "nu"),
				nearWarning("e", e, in.StdDev[1], &z, nil),
				nearWarning("i", i, in.StdDev[2], &z, nil),
				warnWhen(i+2*in.StdDev[2] > pi, "i"),
			)
		},
	}
}

// ClassicalToStatePropagate is ClassicalToState with a gradient and a standard
// deviation for each component. values and stdDev are in the order p, e, i,
// raan, argp, nu, mu; correlation may be nil.
func ClassicalToStatePropagate[T Float](values, stdDev []T, correlation [][]T) (StatePropagated[T], error) {
	if len(values) != 7 || len(stdDev) != 7 {
		return StatePropagated[T]{}, invalid("inputs", "lengths differ")
	}
	r, err := smoothRun(classicalStateSpec(values), values, stdDev, correlation, false)
	if r == nil {
		return StatePropagated[T]{}, err
	}
	return StatePropagated[T]{[3]Propagated[T]{r[0], r[1], r[2]}, [3]Propagated[T]{r[3], r[4], r[5]}}, nil
}

// ClassicalToStateU is ClassicalToState for measured inputs.
func ClassicalToStateU[T Float](p, e, i, raan, argp, nu, mu Measured[T]) (StateU[T], error) {
	m := []Measured[T]{p, e, i, raan, argp, nu, mu}
	v, s := make([]T, 7), make([]T, 7)
	for k, x := range m {
		v[k], s[k] = x.Value, x.StdDev
	}
	r, err := smoothRun(classicalStateSpec(v), v, s, nil, true)
	if r == nil {
		return StateU[T]{}, err
	}
	return StateU[T]{[3]Uncertain[T]{r[0].Output, r[1].Output, r[2].Output}, [3]Uncertain[T]{r[3].Output, r[4].Output, r[5].Output}}, nil
}
