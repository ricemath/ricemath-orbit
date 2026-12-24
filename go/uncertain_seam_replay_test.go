package orbit

import "errors"

// seamRunners lists the replay runners of the functions with formula seams.
// It extends smoothRunners, so one table replays the whole scope.
func seamRunners() map[string]replayRunner {
	m := map[string]replayRunner{}
	add := func(name string, n int, prop func([]float64, []float64, [][]float64) (Propagated[float64], error), plain func([]float64) (float64, error)) {
		m[name] = func(v []float64) (float64, float64, []float64, error) {
			v = pad(v, n)
			p, err := prop(v, std(n), nil)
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
		h, err := PhasingPropagate(v, 1, std(3), nil)
		pl, perr := Phasing(v[0], v[1], 1, v[2])
		return []Propagated[float64]{h.Dv1, h.Tof}, []float64{pl.Dv1, pl.Tof}, errors.Join(perr, err)
	})
	return m
}
