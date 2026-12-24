package orbit

import "errors"

// sd is the reference deviation: 1e-9 for the six-input groups, 0.01 otherwise.
func sd(n int) []float64 {
	if n == 6 {
		return []float64{1e-9, 1e-9, 1e-9, 1e-9, 1e-9, 1e-9}
	}
	return std(n)
}

// seamRunners lists the replay runners of the functions with formula seams.
// It extends smoothRunners, so one table replays the whole scope.
func seamRunners() map[string]replayRunner {
	m := map[string]replayRunner{}
	add := func(name string, n int, prop func([]float64, []float64, [][]float64) (Propagated[float64], error), plain func([]float64) (float64, error)) {
		m[name] = func(v []float64) (float64, float64, []float64, error) {
			v = pad(v, n)
			p, err := prop(v, sd(n), nil)
			pl, perr := plain(v)
			return fromProp(p, err, pl, perr)
		}
	}
	// multi registers one runner per output of a multi-output function.
	multi := func(names []string, n int, run func(v []float64) ([]Propagated[float64], []float64, error)) {
		for i, name := range names {
			m[name] = func(v []float64) (float64, float64, []float64, error) {
				v = pad(v, n)
				p, pl, err := run(v)
				if err != nil {
					return 0, 0, nil, err
				}
				return p[i].Output.Value, pl[i], p[i].Gradient, nil
			}
		}
	}
	add("stumpff_c2", 1, StumpffC2Propagate[float64], func(v []float64) (float64, error) { return StumpffC2(v[0]) })
	add("stumpff_c3", 1, StumpffC3Propagate[float64], func(v []float64) (float64, error) { return StumpffC3(v[0]) })
	add("mean_from_eccentric", 2, MeanFromEccentricPropagate[float64], func(v []float64) (float64, error) { return MeanFromEccentric(v[0], v[1]) })
	add("mean_from_hyperbolic", 2, MeanFromHyperbolicPropagate[float64], func(v []float64) (float64, error) { return MeanFromHyperbolic(v[0], v[1]) })
	add("hyperbolic_from_true", 2, HyperbolicFromTruePropagate[float64], func(v []float64) (float64, error) { return HyperbolicFromTrue(v[0], v[1]) })
	add("combined_plane_change", 3, CombinedPlaneChangePropagate[float64], func(v []float64) (float64, error) { return CombinedPlaneChange(v[0], v[1], v[2]) })
	multi([]string{"bielliptic:dv1", "bielliptic:dv2", "bielliptic:dv3", "bielliptic:tof"}, 4, func(v []float64) ([]Propagated[float64], []float64, error) {
		b, err := BiellipticPropagate(v, std(4), nil)
		pl, perr := Bielliptic(v[0], v[1], v[2], v[3])
		return []Propagated[float64]{b.Dv1, b.Dv2, b.Dv3, b.Tof}, []float64{pl.Dv1, pl.Dv2, pl.Dv3, pl.Tof}, errors.Join(perr, err)
	})
	multi([]string{"phasing:dv", "phasing:tof"}, 3, func(v []float64) ([]Propagated[float64], []float64, error) {
		h, err := PhasingPropagate(v, 2, std(3), nil)
		pl, perr := Phasing(v[0], v[1], 2, v[2])
		return []Propagated[float64]{h.Dv1, h.Tof}, []float64{pl.Dv1, pl.Tof}, errors.Join(perr, err)
	})
	add("eccentric_from_mean", 2, EccentricFromMeanPropagate[float64], func(v []float64) (float64, error) { return EccentricFromMean(v[0], v[1]) })
	add("hyperbolic_from_mean", 2, HyperbolicFromMeanPropagate[float64], func(v []float64) (float64, error) { return HyperbolicFromMean(v[0], v[1]) })
	add("parabolic_mean_from_true", 1, ParabolicMeanFromTruePropagate[float64], func(v []float64) (float64, error) { return ParabolicMeanFromTrue(v[0]) })
	add("nodal_period", 6, NodalPeriodPropagate[float64], func(v []float64) (float64, error) { return NodalPeriod(v[0], v[1], v[2], v[3], v[4], v[5]) })
	add("apsidal_period", 6, ApsidalPeriodPropagate[float64], func(v []float64) (float64, error) { return ApsidalPeriod(v[0], v[1], v[2], v[3], v[4], v[5]) })
	add("sun_synchronous_inclination", 6, SunSynchronousInclinationPropagate[float64], func(v []float64) (float64, error) {
		return SunSynchronousInclination(v[0], v[1], v[2], v[3], v[4], v[5])
	})
	add("sun_synchronous_semi_major_axis", 6, SunSynchronousSemiMajorAxisPropagate[float64], func(v []float64) (float64, error) {
		return SunSynchronousSemiMajorAxis(v[0], v[1], v[2], v[3], v[4], v[5])
	})
	multi([]string{"j2_rates:raan_dot", "j2_rates:argp_dot", "j2_rates:mean_anomaly_dot"}, 6, func(v []float64) ([]Propagated[float64], []float64, error) {
		r, err := NewJ2RatesPropagate(v, sd(6), nil)
		pl, perr := NewJ2Rates(v[0], v[1], v[2], v[3], v[4], v[5])
		return []Propagated[float64]{r.RaanDot, r.ArgpDot, r.MeanAnomalyDot}, []float64{pl.RaanDot, pl.ArgpDot, pl.MeanAnomalyDot}, errors.Join(perr, err)
	})
	return m
}
