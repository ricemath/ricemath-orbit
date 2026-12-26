package orbit

// Uncertain forms of the equinoctial longitude functions, EquinoctialToState and
// UniversalAnomaly, ported from equinoctial_u.rs and propagate_u.rs of the Rust crate.

import "math"

// eccWarning is the near_limit warning for an eccentricity hypot(f, g) that reaches 1
// within 2 standard deviations.
func eccWarning[T Float](f, g, sf, sg T) *Warning {
	e := hypot(f, g)
	var s T
	if e > 0 {
		s = sqrt((f*sf)*(f*sf)+(g*sg)*(g*sg)) / e
	} else {
		s = hypot(sf, sg)
	}
	return warnWhen(e+2*s >= 1, "f")
}

// rootD is sqrt(1 - f^2 - g^2) with its derivatives.
func rootD[T Float](df, dg dual[T]) dual[T] {
	return df.c(1).sub(df.mul(df)).sub(dg.mul(dg)).sqrt()
}

// eccentricD is the eccentric longitude F with its implicit derivative: F - f sin F + g cos F = l.
func eccentricD[T Float](f, g, bigF T, dl, df, dg dual[T]) dual[T] {
	den := 1 - f*cos(bigF) - g*sin(bigF)
	sum := dl.add(df.mulC(sin(bigF))).sub(dg.mulC(cos(bigF)))
	return dual[T]{bigF, sum.mulC(1 / den).g}
}

// longitudeSpec builds the spec of mean_longitude_from_true (0), eccentric_longitude_from_mean (1)
// or true_longitude_from_mean (2).
func longitudeSpec[T Float](kind int, v []T) smoothSpec[T] {
	f, g, l := v[0], v[1], v[2]
	name := "mean_longitude"
	if kind == 0 {
		name = "true_longitude"
	}
	plain := func() (T, error) {
		switch kind {
		case 0:
			return MeanLongitudeFromTrue(f, g, l)
		case 1:
			return EccentricLongitudeFromMean(f, g, l)
		}
		return TrueLongitudeFromMean(f, g, l)
	}
	return spec1([]string{"f", "g", name}, plain, func(pv T) []T {
		df, dg, dl := dvar(3, 0, f), dvar(3, 1, g), dvar(3, 2, l)
		switch kind {
		case 0:
			s := rootD(df, dg)
			sl, cl := dl.sin(), dl.cos()
			bigF := dl.add(dg.mul(cl).sub(df.mul(sl)).atan2(df.c(1).add(s).add(df.mul(cl)).add(dg.mul(sl))).mulC(2))
			return bigF.sub(df.mul(bigF.sin())).add(dg.mul(bigF.cos())).g
		case 1:
			return eccentricD(f, g, pv, dl, df, dg).g
		}
		bigF, err := EccentricLongitudeFromMean(f, g, l)
		if err != nil {
			return []T{T(math.NaN()), T(math.NaN()), T(math.NaN())}
		}
		fd := eccentricD(f, g, bigF, dl, df, dg)
		s := rootD(df, dg)
		sf, cf := fd.sin(), fd.cos()
		y := df.mul(sf).sub(dg.mul(cf))
		x := df.c(1).add(s).sub(df.mul(cf)).sub(dg.mul(sf))
		return fd.add(y.atan2(x).mulC(2)).g
	}, func(_ T, _ []T, in Inputs[T]) *Warning {
		return eccWarning(f, g, in.StdDev[0], in.StdDev[1])
	})
}

// wrapJump returns an error when the output lies within 2 standard deviations of the wrap.
func wrapJump[T Float](out, sd T) error {
	edge := fmin(out, 2*T(math.Pi)-out)
	if sd > 0 && edge <= 2*sd {
		return &UnavailableError{"the output jumps by a whole turn within 2 standard deviations of the nominal point"}
	}
	return nil
}

// longitudeRun checks the wrap before the common run.
func longitudeRun[T Float](sp smoothSpec[T], values, std []T, corr [][]T, mask bool) (Propagated[T], error) {
	in := Inputs[T]{Names: sp.names, Values: values, StdDev: std, Correlation: corr}
	if _, err := in.check(); err != nil {
		return Propagated[T]{}, err
	}
	pv, err := sp.plain()
	if err != nil {
		return Propagated[T]{}, err
	}
	if jerr := wrapJump(pv[0], in.StdDevOf(sp.grads(pv)[0])); jerr != nil {
		return Propagated[T]{}, jerr
	}
	r, err := smoothRun(sp, values, std, corr, mask)
	if err != nil {
		return Propagated[T]{}, err
	}
	return r[0], nil
}

func longitudeProp[T Float](kind int, values, stdDev []T, corr [][]T) (Propagated[T], error) {
	if len(values) != 3 || len(stdDev) != 3 {
		return Propagated[T]{}, invalid("inputs", "lengths differ")
	}
	return longitudeRun(longitudeSpec(kind, values), values, stdDev, corr, false)
}

func longitudeU[T Float](kind int, f, g, l Measured[T]) (Uncertain[T], error) {
	v, s := split([]Measured[T]{f, g, l})
	r, err := longitudeRun(longitudeSpec(kind, v), v, s, nil, true)
	if err != nil {
		nan := T(math.NaN())
		return Uncertain[T]{Value: nan, StdDev: nan, Err: err}, err
	}
	return r.Output, nil
}

// MeanLongitudeFromTruePropagate is MeanLongitudeFromTrue with a gradient and a standard
// deviation. The output is unavailable within 2 standard deviations of the wrap at 0 and 2 pi.
func MeanLongitudeFromTruePropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return longitudeProp(0, values, stdDev, correlation)
}

// MeanLongitudeFromTrueU is MeanLongitudeFromTrue for measured inputs.
func MeanLongitudeFromTrueU[T Float](f, g, trueLongitude Measured[T]) (Uncertain[T], error) {
	return longitudeU(0, f, g, trueLongitude)
}

// EccentricLongitudeFromMeanPropagate is EccentricLongitudeFromMean with a gradient and a standard deviation.
func EccentricLongitudeFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return longitudeProp(1, values, stdDev, correlation)
}

// EccentricLongitudeFromMeanU is EccentricLongitudeFromMean for measured inputs.
func EccentricLongitudeFromMeanU[T Float](f, g, meanLongitude Measured[T]) (Uncertain[T], error) {
	return longitudeU(1, f, g, meanLongitude)
}

// TrueLongitudeFromMeanPropagate is TrueLongitudeFromMean with a gradient and a standard deviation.
func TrueLongitudeFromMeanPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	return longitudeProp(2, values, stdDev, correlation)
}

// TrueLongitudeFromMeanU is TrueLongitudeFromMean for measured inputs.
func TrueLongitudeFromMeanU[T Float](f, g, meanLongitude Measured[T]) (Uncertain[T], error) {
	return longitudeU(2, f, g, meanLongitude)
}

func equinoctialStateSpec[T Float](v []T) smoothSpec[T] {
	p, f, g, h, k, l, mu := v[0], v[1], v[2], v[3], v[4], v[5], v[6]
	return smoothSpec[T]{
		names: []string{"p", "f", "g", "h", "k", "l", "mu"},
		plain: func() ([]T, error) {
			s, err := EquinoctialToState(Equinoctial[T]{P: p, F: f, G: g, H: h, K: k, L: l}, mu)
			return []T{s.R[0], s.R[1], s.R[2], s.V[0], s.V[1], s.V[2]}, err
		},
		grads: func([]T) [][]T {
			dp, df, dg, dh, dk, dl, dm := dvar(7, 0, p), dvar(7, 1, f), dvar(7, 2, g), dvar(7, 3, h), dvar(7, 4, k), dvar(7, 5, l), dvar(7, 6, mu)
			one := dp.c(1)
			cl, sl := dl.cos(), dl.sin()
			w := one.add(df.mul(cl)).add(dg.mul(sl))
			inverse := one.div(one.add(dh.mul(dh)).add(dk.mul(dk)))
			hk := dh.mul(dk).mulC(2)
			fhat := []dual[T]{one.sub(dk.mul(dk)).add(dh.mul(dh)), hk, dk.mulC(2).neg()}
			ghat := []dual[T]{hk, one.add(dk.mul(dk)).sub(dh.mul(dh)), dh.mulC(2)}
			a := dp.div(w)
			b := dm.div(dp).sqrt()
			out := make([][]T, 6)
			for j := 0; j < 3; j++ {
				fj, gj := fhat[j].mul(inverse), ghat[j].mul(inverse)
				out[j] = a.mul(cl.mul(fj).add(sl.mul(gj))).g
				out[3+j] = b.mul(dg.add(sl).neg().mul(fj).add(df.add(cl).mul(gj))).g
			}
			return out
		},
		warning: func(_ []T, _ [][]T, in Inputs[T]) *Warning {
			df, dg, dl := dvar(7, 1, f), dvar(7, 2, g), dvar(7, 5, l)
			w := df.c(1).add(df.mul(dl.cos())).add(dg.mul(dl.sin()))
			z := T(0)
			return firstWarning(
				warnWhen(w.v-2*in.StdDevOf(w.g) <= 0, "l"),
				nearWarning("p", p, in.StdDev[0], &z, nil),
			)
		},
	}
}

// EquinoctialToStatePropagate is EquinoctialToState with a gradient and a standard
// deviation for each component. values and stdDev are in the order p, f, g, h, k, l, mu.
func EquinoctialToStatePropagate[T Float](values, stdDev []T, correlation [][]T) (StatePropagated[T], error) {
	if len(values) != 7 || len(stdDev) != 7 {
		return StatePropagated[T]{}, invalid("inputs", "lengths differ")
	}
	r, err := smoothRun(equinoctialStateSpec(values), values, stdDev, correlation, false)
	if r == nil {
		return StatePropagated[T]{}, err
	}
	return StatePropagated[T]{[3]Propagated[T]{r[0], r[1], r[2]}, [3]Propagated[T]{r[3], r[4], r[5]}}, nil
}

// EquinoctialToStateU is EquinoctialToState for measured inputs.
func EquinoctialToStateU[T Float](p, f, g, h, k, l, mu Measured[T]) (StateU[T], error) {
	v, s := split([]Measured[T]{p, f, g, h, k, l, mu})
	r, err := smoothRun(equinoctialStateSpec(v), v, s, nil, true)
	if r == nil {
		return StateU[T]{}, err
	}
	return StateU[T]{[3]Uncertain[T]{r[0].Output, r[1].Output, r[2].Output}, [3]Uncertain[T]{r[3].Output, r[4].Output, r[5].Output}}, nil
}

func universalSpec[T Float](v []T) smoothSpec[T] {
	r0, rv0, alpha, dt, mu := v[0], v[1], v[2], v[3], v[4]
	return spec1([]string{"r0", "rv0", "alpha", "dt", "mu"}, func() (T, error) { return UniversalAnomaly(r0, rv0, alpha, dt, mu) }, func(chi T) []T {
		nan := []T{T(math.NaN()), T(math.NaN()), T(math.NaN()), T(math.NaN()), T(math.NaN())}
		dr, dv, da, dd, dm := dvar(5, 0, r0), dvar(5, 1, rv0), dvar(5, 2, alpha), dvar(5, 3, dt), dvar(5, 4, mu)
		// The universal Kepler equation F(chi; r0, rv0, alpha, dt, mu) = 0 at the solved chi.
		psi := alpha * chi * chi
		c2, err := StumpffC2(psi)
		if err != nil {
			return nan
		}
		c3, err := StumpffC3(psi)
		if err != nil {
			return nan
		}
		c2p, err := StumpffC2Propagate([]T{psi}, []T{0}, nil)
		if err != nil {
			return nan
		}
		c3p, err := StumpffC3Propagate([]T{psi}, []T{0}, nil)
		if err != nil {
			return nan
		}
		dpsi := da.mulC(chi * chi)
		dc2 := dpsi.chain(c2, c2p.Gradient[0])
		dc3 := dpsi.chain(c3, c3p.Gradient[0])
		sqrtMu := dm.sqrt()
		chi2 := chi * chi
		f := dv.div(sqrtMu).mulC(chi2).mul(dc2).
			add(dr.c(1).sub(da.mul(dr)).mulC(chi2 * chi).mul(dc3)).
			add(dr.mulC(chi)).
			sub(sqrtMu.mul(dd))
		fp := chi2*c2 + (rv0/sqrt(mu))*chi*(1-psi*c3) + r0*(1-psi*c2)
		g := make([]T, 5)
		for i, x := range f.g {
			g[i] = -x / fp
		}
		return g
	}, func(_ T, _ []T, in Inputs[T]) *Warning {
		return firstWarning(above0("r0", r0, in.StdDev[0]), above0("mu", mu, in.StdDev[4]))
	})
}

// UniversalAnomalyPropagate is UniversalAnomaly with a gradient and a standard deviation.
// values and stdDev are in the order r0, rv0, alpha, dt, mu. The gradient is the implicit
// derivative of the universal Kepler equation.
func UniversalAnomalyPropagate[T Float](values, stdDev []T, correlation [][]T) (Propagated[T], error) {
	if len(values) != 5 || len(stdDev) != 5 {
		return Propagated[T]{}, invalid("inputs", "lengths differ")
	}
	return one1(universalSpec(values), values, stdDev, correlation)
}

// UniversalAnomalyU is UniversalAnomaly for measured inputs.
func UniversalAnomalyU[T Float](r0, rv0, alpha, dt, mu Measured[T]) (Uncertain[T], error) {
	return oneU(universalSpec([]T{r0.Value, rv0.Value, alpha.Value, dt.Value, mu.Value}), r0, rv0, alpha, dt, mu)
}
