package orbit

import "math"

// Uncertain forms of Bielliptic, CombinedPlaneChange and Phasing, ported from
// maneuver_u.rs. The gradients come from derivative numbers over the plain formulas.

// BiEllipticPropagated holds the four outputs of BiellipticPropagate.
type BiEllipticPropagated[T Float] struct{ Dv1, Dv2, Dv3, Tof Propagated[T] }

// BiEllipticU holds the four outputs of BiellipticU.
type BiEllipticU[T Float] struct{ Dv1, Dv2, Dv3, Tof Uncertain[T] }

// dualSpec builds a spec whose gradients are the derivative parts of outs.
func dualSpec[T Float](names []string, plain func() ([]T, error), outs func() []dual[T], warn func(in Inputs[T]) *Warning) smoothSpec[T] {
	sp := smoothSpec[T]{names: names, plain: plain}
	sp.grads = func([]T) [][]T {
		d := outs()
		g := make([][]T, len(d))
		for i := range d {
			g[i] = d[i].g
		}
		return g
	}
	if warn != nil {
		sp.warning = func(_ []T, _ [][]T, in Inputs[T]) *Warning { return warn(in) }
	}
	return sp
}

func vars[T Float](v ...T) []dual[T] {
	d := make([]dual[T], len(v))
	for i, x := range v {
		d[i] = dvar(len(v), i, x)
	}
	return d
}

func bielliptic4[T Float](r1, rb, r2, mu T) smoothSpec[T] {
	return dualSpec([]string{"r1", "rb", "r2", "mu"},
		func() ([]T, error) {
			b, err := Bielliptic(r1, rb, r2, mu)
			return []T{b.Dv1, b.Dv2, b.Dv3, b.Tof}, err
		},
		func() []dual[T] {
			v := vars(r1, rb, r2, mu)
			x1, xb, x2, xm := v[0], v[1], v[2], v[3]
			s := x1.add(xb)
			d := xb.sub(x1).div(s)
			qTo := xb.mulC(2).div(s).sqrt()
			dv1 := xm.div(x1).sqrt().mul(d).div(qTo.addC(1))
			x := x2.div(x2.add(xb))
			y := x1.div(x1.add(xb))
			gap := xb.mul(x2.sub(x1)).div(x2.add(xb).mul(x1.add(xb)))
			dv2 := xm.mulC(2).div(xb).sqrt().mul(gap).div(x.sqrt().add(y.sqrt()))
			qRb := xb.mulC(2).div(x2.add(xb)).sqrt()
			dv3 := xm.div(x2).sqrt().mul(xb.sub(x2)).div(x2.add(xb)).div(qRb.addC(1)).neg()
			a1, a2 := x1.add(xb).mulC(0.5), x2.add(xb).mulC(0.5)
			tof := a1.mul(a1.div(xm).sqrt()).add(a2.mul(a2.div(xm).sqrt())).mulC(T(math.Pi))
			return []dual[T]{dv1, dv2, dv3, tof}
		},
		func(in Inputs[T]) *Warning {
			big := fmax(r1, r2)
			return firstWarning(above0("r1", r1, in.StdDev[0]), above0("r2", r2, in.StdDev[2]), above0("mu", mu, in.StdDev[3]),
				nearWarning("rb", rb, in.StdDev[1], &big, nil),
				warnWhen(r1+2*in.StdDev[0] >= rb, "r1"), warnWhen(r2+2*in.StdDev[2] >= rb, "r2"))
		})
}

// BiellipticPropagate is Bielliptic with a gradient and a standard deviation for each output.
// Values are r1, rb, r2, mu.
func BiellipticPropagate[T Float](values, stdDev []T, correlation [][]T) (BiEllipticPropagated[T], error) {
	if len(values) != 4 || len(stdDev) != 4 {
		return BiEllipticPropagated[T]{}, invalid("inputs", "lengths differ")
	}
	r, err := smoothRun(bielliptic4(values[0], values[1], values[2], values[3]), values, stdDev, correlation, false)
	if r == nil {
		return BiEllipticPropagated[T]{}, err
	}
	return BiEllipticPropagated[T]{r[0], r[1], r[2], r[3]}, nil
}

// BiellipticU is Bielliptic for measured inputs.
func BiellipticU[T Float](r1, rb, r2, mu Measured[T]) (BiEllipticU[T], error) {
	v := []T{r1.Value, rb.Value, r2.Value, mu.Value}
	r, err := smoothRun(bielliptic4(v[0], v[1], v[2], v[3]), v, []T{r1.StdDev, rb.StdDev, r2.StdDev, mu.StdDev}, nil, true)
	if r == nil {
		return BiEllipticU[T]{}, err
	}
	return BiEllipticU[T]{r[0].Output, r[1].Output, r[2].Output, r[3].Output}, nil
}

func combinedSpec[T Float](v1, v2, angle T, std []T, corr [][]T) smoothSpec[T] {
	build := func() (dual[T], dual[T], dual[T]) {
		x := vars(v1, v2, angle)
		lateral := x[0].mul(x[1]).sqrt().mulC(2).mul(x[2].mulC(0.5).sin())
		diff := x[0].sub(x[1])
		return diff.hypot(lateral), diff, lateral
	}
	return dualSpec([]string{"v1", "v2", "angle"},
		func() ([]T, error) {
			p, err := CombinedPlaneChange(v1, v2, angle)
			if err != nil {
				return nil, err
			}
			// Corner at v1 = v2 and angle = 0: the slope depends on the direction.
			_, diff, lateral := build()
			in := Inputs[T]{StdDev: std, Correlation: corr}
			if sd := in.StdDevOf(diff.g) + in.StdDevOf(lateral.g); sd > 0 && p <= 2*sd {
				return nil, &UnavailableError{"the slope depends on the direction near v1 = v2 and angle = 0"}
			}
			return []T{p}, nil
		},
		func() []dual[T] { h, _, _ := build(); return []dual[T]{h} },
		func(in Inputs[T]) *Warning {
			z, pi := T(0), T(math.Pi)
			return firstWarning(above0("v1", v1, std[0]), above0("v2", v2, std[1]), nearWarning("angle", angle, std[2], &z, &pi))
		})
}

// CombinedPlaneChangePropagate is CombinedPlaneChange with a gradient and a standard deviation.
// The result is unavailable at and near v1 = v2 with angle = 0.
func CombinedPlaneChangePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return oneProp(3, values, stdDev, correlation, func() smoothSpec[T] {
		return combinedSpec(values[0], values[1], values[2], stdDev, correlation)
	})
}

// CombinedPlaneChangeU is CombinedPlaneChange for measured inputs.
func CombinedPlaneChangeU[T Float](v1, v2, angle Measured[T]) (Uncertain[T], error) {
	return oneU(combinedSpec(v1.Value, v2.Value, angle.Value, []T{v1.StdDev, v2.StdDev, angle.StdDev}, nil), v1, v2, angle)
}

func phasingSpec[T Float](r, phase T, revs uint32, mu T) smoothSpec[T] {
	return dualSpec([]string{"r", "phase", "mu"},
		func() ([]T, error) {
			h, err := Phasing(r, phase, revs, mu)
			return []T{h.Dv1, h.Dv2, h.Tof}, err
		},
		func() []dual[T] {
			turns := T(T(revs>>16)*256*256) + T(revs&65535)
			tau := T(2*math.Pi) * turns
			v := vars(r, phase, mu)
			xr, xp, xm := v[0], v[1], v[2]
			fraction := xp.neg().div(xp.c(tau))
			gap := fraction.ln1p().mulC(-(T(2) / 3)).expM1()
			circular := xm.div(xr).sqrt()
			dv := circular.mul(gap.absolute()).div(gap.oneMinus().sqrt().addC(1))
			tof := xp.c(tau).sub(xp).mul(xr).div(circular)
			return []dual[T]{dv, dv, tof}
		},
		func(in Inputs[T]) *Warning {
			sp := in.StdDev[1]
			return firstWarning(above0("r", r, in.StdDev[0]), above0("mu", mu, in.StdDev[2]),
				warnWhen(abs(phase) <= 2*sp || abs(phase)+2*sp >= T(2*math.Pi), "phase"))
		})
}

// PhasingPropagate is Phasing with a gradient and a standard deviation for each output.
// Values are r, phase, mu; the integer revs is never differentiated.
func PhasingPropagate[T Float](values []T, revs uint32, stdDev []T, correlation [][]T) (HohmannPropagated[T], error) {
	if len(values) != 3 || len(stdDev) != 3 {
		return HohmannPropagated[T]{}, invalid("inputs", "lengths differ")
	}
	r, err := smoothRun(phasingSpec(values[0], values[1], revs, values[2]), values, stdDev, correlation, false)
	if r == nil {
		return HohmannPropagated[T]{}, err
	}
	return HohmannPropagated[T]{r[0], r[1], r[2]}, nil
}

// PhasingU is Phasing for measured inputs.
func PhasingU[T Float](r, phase Measured[T], revs uint32, mu Measured[T]) (HohmannU[T], error) {
	v := []T{r.Value, phase.Value, mu.Value}
	res, err := smoothRun(phasingSpec(v[0], v[1], revs, v[2]), v, []T{r.StdDev, phase.StdDev, mu.StdDev}, nil, true)
	if res == nil {
		return HohmannU[T]{}, err
	}
	return HohmannU[T]{res[0].Output, res[1].Output, res[2].Output}, nil
}
