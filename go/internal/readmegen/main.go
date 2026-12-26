// Command readmegen writes the README sections of the seam-function U and Propagate
// forms into go/README.md. Run it from the go folder. The example outputs come from
// running the same calls, so the page and the code cannot differ.
package main

import (
	"fmt"
	"os"
	"strings"

	orbit "ricemath.com/orbit"
)

type (
	U = orbit.Uncertain[float64]
	P = orbit.Propagated[float64]
	M = orbit.Measured[float64]
)

type spec struct {
	name   string
	params []string
	vals   []float64
	std    []float64
	multi  string // field of the first output for a multi-output result, or ""
	retP   string
	retU   string
	revs   bool // Phasing: the integer revs sits after the second value
	prop   func(v, s []float64) (U, error)
	u      func(m []M) (U, error)
}

func p1(f func([]float64, []float64, [][]float64) (P, error)) func(v, s []float64) (U, error) {
	return func(v, s []float64) (U, error) { r, err := f(v, s, nil); return r.Output, err }
}

func seamSpecs() []spec {
	return []spec{
		{
			name: "StumpffC2", params: []string{"psi"}, vals: []float64{0.5}, std: []float64{0.01},
			prop: p1(orbit.StumpffC2Propagate[float64]), u: func(m []M) (U, error) { return orbit.StumpffC2U(m[0]) },
		},
		{
			name: "StumpffC3", params: []string{"psi"}, vals: []float64{2.5}, std: []float64{0.01},
			prop: p1(orbit.StumpffC3Propagate[float64]), u: func(m []M) (U, error) { return orbit.StumpffC3U(m[0]) },
		},
		{
			name: "MeanFromEccentric", params: []string{"eccentricAnomaly", "e"}, vals: []float64{0.5, 0.3}, std: []float64{0.01, 0},
			prop: p1(orbit.MeanFromEccentricPropagate[float64]), u: func(m []M) (U, error) { return orbit.MeanFromEccentricU(m[0], m[1]) },
		},
		{
			name: "MeanFromHyperbolic", params: []string{"hyperbolicAnomaly", "e"}, vals: []float64{0.5, 1.6}, std: []float64{0.01, 0},
			prop: p1(orbit.MeanFromHyperbolicPropagate[float64]), u: func(m []M) (U, error) { return orbit.MeanFromHyperbolicU(m[0], m[1]) },
		},
		{
			name: "HyperbolicFromTrue", params: []string{"trueAnomaly", "e"}, vals: []float64{0.5, 1.6}, std: []float64{0.01, 0},
			prop: p1(orbit.HyperbolicFromTruePropagate[float64]), u: func(m []M) (U, error) { return orbit.HyperbolicFromTrueU(m[0], m[1]) },
		},
		{
			name: "CombinedPlaneChange", params: []string{"v1", "v2", "angle"}, vals: []float64{7, 5, 0.5}, std: []float64{0.01, 0, 0},
			prop: p1(orbit.CombinedPlaneChangePropagate[float64]), u: func(m []M) (U, error) { return orbit.CombinedPlaneChangeU(m[0], m[1], m[2]) },
		},
		{
			name: "Bielliptic", params: []string{"r1", "rb", "r2", "mu"}, vals: []float64{1, 5, 3, 1}, std: []float64{0.01, 0, 0, 0},
			multi: "Dv1", retP: "BiEllipticPropagated[T]", retU: "BiEllipticU[T]",
			prop: func(v, s []float64) (U, error) {
				r, err := orbit.BiellipticPropagate(v, s, nil)
				return r.Dv1.Output, err
			},
			u: func(m []M) (U, error) { r, err := orbit.BiellipticU(m[0], m[1], m[2], m[3]); return r.Dv1, err },
		},
		{
			name: "Phasing", params: []string{"r", "phase", "mu"}, vals: []float64{1, 0.5, 1}, std: []float64{0.01, 0, 0}, revs: true,
			multi: "Dv1", retP: "HohmannPropagated[T]", retU: "HohmannU[T]",
			prop: func(v, s []float64) (U, error) {
				r, err := orbit.PhasingPropagate(v, 2, s, nil)
				return r.Dv1.Output, err
			},
			u: func(m []M) (U, error) { r, err := orbit.PhasingU(m[0], m[1], 2, m[2]); return r.Dv1, err },
		},
	}
}

func j2Specs() []spec {
	j2v := []float64{1.3, 0.1, 0.5, 1.0, 0.001, 0.7}
	j2s := []float64{1e-6, 0, 0, 0, 0, 0}
	j2p := []string{"a", "e", "i", "mu", "j2", "rEq"}
	return []spec{
		{
			name: "NewJ2Rates", params: j2p, vals: j2v, std: j2s, multi: "RaanDot", retP: "J2RatesPropagated[T]", retU: "J2RatesU[T]",
			prop: func(v, s []float64) (U, error) {
				r, err := orbit.NewJ2RatesPropagate(v, s, nil)
				return r.RaanDot.Output, err
			},
			u: func(m []M) (U, error) {
				r, err := orbit.NewJ2RatesU(m[0], m[1], m[2], m[3], m[4], m[5])
				return r.RaanDot, err
			},
		},
		{
			name: "NodalPeriod", params: j2p, vals: j2v, std: j2s,
			prop: p1(orbit.NodalPeriodPropagate[float64]), u: func(m []M) (U, error) { return orbit.NodalPeriodU(m[0], m[1], m[2], m[3], m[4], m[5]) },
		},
		{
			name: "ApsidalPeriod", params: j2p, vals: j2v, std: j2s,
			prop: p1(orbit.ApsidalPeriodPropagate[float64]), u: func(m []M) (U, error) { return orbit.ApsidalPeriodU(m[0], m[1], m[2], m[3], m[4], m[5]) },
		},
		{
			name: "SunSynchronousInclination", params: []string{"a", "e", "raanDot", "mu", "j2", "rEq"}, vals: []float64{1.3, 0.1, -0.0001, 1.0, 0.001, 0.7}, std: j2s,
			prop: p1(orbit.SunSynchronousInclinationPropagate[float64]),
			u: func(m []M) (U, error) {
				return orbit.SunSynchronousInclinationU(m[0], m[1], m[2], m[3], m[4], m[5])
			},
		},
		{
			name: "SunSynchronousSemiMajorAxis", params: []string{"e", "i", "raanDot", "mu", "j2", "rEq"}, vals: []float64{0.1, 2.0, 0.001, 1.0, 0.001, 1.0}, std: []float64{0, 0, 1e-6, 0, 0, 0},
			prop: p1(orbit.SunSynchronousSemiMajorAxisPropagate[float64]),
			u: func(m []M) (U, error) {
				return orbit.SunSynchronousSemiMajorAxisU(m[0], m[1], m[2], m[3], m[4], m[5])
			},
		},
		{
			name: "EccentricFromMean", params: []string{"meanAnomaly", "e"}, vals: []float64{0.5, 0.3}, std: []float64{0.01, 0},
			prop: p1(orbit.EccentricFromMeanPropagate[float64]), u: func(m []M) (U, error) { return orbit.EccentricFromMeanU(m[0], m[1]) },
		},
		{
			name: "HyperbolicFromMean", params: []string{"meanAnomaly", "e"}, vals: []float64{0.5, 1.6}, std: []float64{0.01, 0},
			prop: p1(orbit.HyperbolicFromMeanPropagate[float64]), u: func(m []M) (U, error) { return orbit.HyperbolicFromMeanU(m[0], m[1]) },
		},
		{
			name: "ParabolicMeanFromTrue", params: []string{"trueAnomaly"}, vals: []float64{1.0}, std: []float64{0.01},
			prop: p1(orbit.ParabolicMeanFromTruePropagate[float64]), u: func(m []M) (U, error) { return orbit.ParabolicMeanFromTrueU(m[0]) },
		},
		{
			name: "TrueFromMean", params: []string{"meanAnomaly", "e"}, vals: []float64{0.5, 0.3}, std: []float64{0.01, 0},
			prop: p1(orbit.TrueFromMeanPropagate[float64]), u: func(m []M) (U, error) { return orbit.TrueFromMeanU(m[0], m[1]) },
		},
		{
			name: "TimeOfFlight", params: []string{"p", "e", "nu1", "nu2", "mu"}, vals: []float64{1, 0.3, 0.2, 1.0, 1}, std: []float64{0.001, 0, 0, 0, 0},
			prop: p1(orbit.TimeOfFlightPropagate[float64]), u: func(m []M) (U, error) { return orbit.TimeOfFlightU(m[0], m[1], m[2], m[3], m[4]) },
		},
		{
			name: "TrueAtTime", params: []string{"p", "e", "nu0", "dt", "mu"}, vals: []float64{1, 0.3, 0.2, 0.5, 1}, std: []float64{0.001, 0, 0, 0, 0},
			prop: p1(orbit.TrueAtTimePropagate[float64]), u: func(m []M) (U, error) { return orbit.TrueAtTimeU(m[0], m[1], m[2], m[3], m[4]) },
		},
	}
}

func smoothSpecs() []spec {
	return []spec{
		{
			name: "TrueFromEccentric", params: []string{"eccentricAnomaly", "e"}, vals: []float64{0.5, 0.3}, std: []float64{0.01, 0},
			prop: p1(orbit.TrueFromEccentricPropagate[float64]), u: func(m []M) (U, error) { return orbit.TrueFromEccentricU(m[0], m[1]) },
		},
		{
			name: "EccentricFromTrue", params: []string{"trueAnomaly", "e"}, vals: []float64{0.5, 0.3}, std: []float64{0.01, 0},
			prop: p1(orbit.EccentricFromTruePropagate[float64]), u: func(m []M) (U, error) { return orbit.EccentricFromTrueU(m[0], m[1]) },
		},
		{
			name: "TrueFromHyperbolic", params: []string{"hyperbolicAnomaly", "e"}, vals: []float64{0.5, 1.6}, std: []float64{0.01, 0},
			prop: p1(orbit.TrueFromHyperbolicPropagate[float64]), u: func(m []M) (U, error) { return orbit.TrueFromHyperbolicU(m[0], m[1]) },
		},
		{
			name: "TrueFromParabolicMean", params: []string{"meanAnomaly"}, vals: []float64{0.5}, std: []float64{0.01},
			prop: p1(orbit.TrueFromParabolicMeanPropagate[float64]), u: func(m []M) (U, error) { return orbit.TrueFromParabolicMeanU(m[0]) },
		},
		{
			name: "FlightPathAngle", params: []string{"e", "nu"}, vals: []float64{0.3, 0.5}, std: []float64{0.01, 0},
			prop: p1(orbit.FlightPathAnglePropagate[float64]), u: func(m []M) (U, error) { return orbit.FlightPathAngleU(m[0], m[1]) },
		},
		{
			name: "RadiusAtTrue", params: []string{"p", "e", "nu"}, vals: []float64{1, 0.3, 0.5}, std: []float64{0.01, 0, 0},
			prop: p1(orbit.RadiusAtTruePropagate[float64]), u: func(m []M) (U, error) { return orbit.RadiusAtTrueU(m[0], m[1], m[2]) },
		},
		{
			name: "SpeedAtTrue", params: []string{"p", "e", "nu", "mu"}, vals: []float64{1, 0.3, 0.5, 1}, std: []float64{0.01, 0, 0, 0},
			prop: p1(orbit.SpeedAtTruePropagate[float64]), u: func(m []M) (U, error) { return orbit.SpeedAtTrueU(m[0], m[1], m[2], m[3]) },
		},
		{
			name: "PlaneChange", params: []string{"v", "angle"}, vals: []float64{1, 0.5}, std: []float64{0.01, 0},
			prop: p1(orbit.PlaneChangePropagate[float64]), u: func(m []M) (U, error) { return orbit.PlaneChangeU(m[0], m[1]) },
		},
		{
			name: "DepartureDeltaV", params: []string{"r", "vInf", "mu"}, vals: []float64{2, 0.5, 1}, std: []float64{0.01, 0, 0},
			prop: p1(orbit.DepartureDeltaVPropagate[float64]), u: func(m []M) (U, error) { return orbit.DepartureDeltaVU(m[0], m[1], m[2]) },
		},
		{
			name: "RendezvousPhaseAngle", params: []string{"r1", "r2", "mu"}, vals: []float64{1, 2, 1}, std: []float64{0.01, 0, 0},
			prop: p1(orbit.RendezvousPhaseAnglePropagate[float64]), u: func(m []M) (U, error) { return orbit.RendezvousPhaseAngleU(m[0], m[1], m[2]) },
		},
		{
			name: "NewHohmann", params: []string{"r1", "r2", "mu"}, vals: []float64{1, 2, 1}, std: []float64{0.01, 0, 0},
			multi: "Dv1", retP: "HohmannPropagated[T]", retU: "HohmannU[T]",
			prop: func(v, s []float64) (U, error) {
				r, err := orbit.NewHohmannPropagate(v, s, nil)
				return r.Dv1.Output, err
			},
			u: func(m []M) (U, error) {
				r, err := orbit.NewHohmannU(m[0], m[1], m[2])
				return r.Dv1, err
			},
		},
	}
}

// remainingSpecs lists the functions added by the all-functions task: the state,
// element, longitude and universal-anomaly conversions.
func remainingSpecs() []spec {
	one := []float64{0.01, 0, 0, 0, 0, 0, 0}
	kep := []float64{1, 0.1, 0.5, 0.3, 0.2, 0.4, 1}
	return []spec{
		{
			name: "TrueAtRadius", params: []string{"p", "e", "r"}, vals: []float64{1, 0.5, 1.2}, std: []float64{0.01, 0, 0},
			prop: p1(orbit.TrueAtRadiusPropagate[float64]), u: func(m []M) (U, error) { return orbit.TrueAtRadiusU(m[0], m[1], m[2]) },
		},
		{
			name: "ClassicalToState", params: []string{"p", "e", "i", "raan", "argp", "nu", "mu"}, vals: kep, std: one,
			multi: "R[0]", retP: "StatePropagated[T]", retU: "StateU[T]",
			prop: func(v, s []float64) (U, error) {
				r, err := orbit.ClassicalToStatePropagate(v, s, nil)
				return r.R[0].Output, err
			},
			u: func(m []M) (U, error) {
				r, err := orbit.ClassicalToStateU(m[0], m[1], m[2], m[3], m[4], m[5], m[6])
				return r.R[0], err
			},
		},
		{
			name: "ClassicalToDelaunay", params: []string{"p", "e", "i", "raan", "argp", "nu", "mu"}, vals: kep, std: one,
			multi: "BigL", retP: "DelaunayPropagated[T]", retU: "DelaunayU[T]",
			prop: func(v, s []float64) (U, error) {
				r, err := orbit.ClassicalToDelaunayPropagate(v, s, nil)
				return r.BigL.Output, err
			},
			u: func(m []M) (U, error) {
				r, err := orbit.ClassicalToDelaunayU(m[0], m[1], m[2], m[3], m[4], m[5], m[6])
				return r.BigL, err
			},
		},
		{
			name: "DelaunayToClassical", params: []string{"bigL", "bigG", "bigH", "l", "g", "h", "mu"}, vals: []float64{1.4, 1.2, 0.5, 0.8, 0.3, 0.6, 1}, std: one,
			multi: "E", retP: "ClassicalPropagated[T]", retU: "ClassicalU[T]",
			prop: func(v, s []float64) (U, error) {
				r, err := orbit.DelaunayToClassicalPropagate(v, s, nil)
				return r.E.Output, err
			},
			u: func(m []M) (U, error) {
				r, err := orbit.DelaunayToClassicalU(m[0], m[1], m[2], m[3], m[4], m[5], m[6])
				return r.E, err
			},
		},
		{
			name: "ClassicalToEquinoctial", params: []string{"p", "e", "i", "raan", "argp", "nu"}, vals: []float64{1, 0.1, 0.5, 0.3, 0.2, 0.7}, std: []float64{0, 0.01, 0, 0, 0, 0},
			multi: "F", retP: "EquinoctialPropagated[T]", retU: "EquinoctialU[T]",
			prop: func(v, s []float64) (U, error) {
				r, err := orbit.ClassicalToEquinoctialPropagate(v, s, nil)
				return r.F.Output, err
			},
			u: func(m []M) (U, error) {
				r, err := orbit.ClassicalToEquinoctialU(m[0], m[1], m[2], m[3], m[4], m[5])
				return r.F, err
			},
		},
		{
			name: "EquinoctialToClassical", params: []string{"p", "f", "g", "h", "k", "l"}, vals: []float64{1, 0.1, 0.2, 0.05, 0.03, 0.7}, std: []float64{0, 0.01, 0, 0, 0, 0},
			multi: "E", retP: "ClassicalPropagated[T]", retU: "ClassicalU[T]",
			prop: func(v, s []float64) (U, error) {
				r, err := orbit.EquinoctialToClassicalPropagate(v, s, nil)
				return r.E.Output, err
			},
			u: func(m []M) (U, error) {
				r, err := orbit.EquinoctialToClassicalU(m[0], m[1], m[2], m[3], m[4], m[5])
				return r.E, err
			},
		},
		{
			name: "EquinoctialToState", params: []string{"p", "f", "g", "h", "k", "l", "mu"}, vals: []float64{1, 0.1, 0.05, 0.2, 0.1, 0.7, 1}, std: one,
			multi: "R[0]", retP: "StatePropagated[T]", retU: "StateU[T]",
			prop: func(v, s []float64) (U, error) {
				r, err := orbit.EquinoctialToStatePropagate(v, s, nil)
				return r.R[0].Output, err
			},
			u: func(m []M) (U, error) {
				r, err := orbit.EquinoctialToStateU(m[0], m[1], m[2], m[3], m[4], m[5], m[6])
				return r.R[0], err
			},
		},
	}
}

// longitudeSpecs lists the longitude, universal anomaly and J2 propagation functions.
func longitudeSpecs() []spec {
	longs := func(name, last string, plain func(m []M) (U, error), prop func([]float64, []float64, [][]float64) (P, error)) spec {
		return spec{
			name: name, params: []string{"f", "g", last}, vals: []float64{0.1, 0.2, 1.0}, std: []float64{0.01, 0, 0},
			prop: p1(prop), u: plain,
		}
	}
	return []spec{
		longs("MeanLongitudeFromTrue", "trueLongitude", func(m []M) (U, error) { return orbit.MeanLongitudeFromTrueU(m[0], m[1], m[2]) }, orbit.MeanLongitudeFromTruePropagate[float64]),
		longs("EccentricLongitudeFromMean", "meanLongitude", func(m []M) (U, error) { return orbit.EccentricLongitudeFromMeanU(m[0], m[1], m[2]) }, orbit.EccentricLongitudeFromMeanPropagate[float64]),
		longs("TrueLongitudeFromMean", "meanLongitude", func(m []M) (U, error) { return orbit.TrueLongitudeFromMeanU(m[0], m[1], m[2]) }, orbit.TrueLongitudeFromMeanPropagate[float64]),
		{
			name: "UniversalAnomaly", params: []string{"r0", "rv0", "alpha", "dt", "mu"}, vals: []float64{1, 0.3, 1, 0.7, 1}, std: []float64{0.01, 0, 0, 0, 0},
			prop: p1(orbit.UniversalAnomalyPropagate[float64]), u: func(m []M) (U, error) { return orbit.UniversalAnomalyU(m[0], m[1], m[2], m[3], m[4]) },
		},
		{
			name: "PropagateJ2Secular", params: []string{"p", "e", "i", "raan", "argp", "nu", "dt", "mu", "j2", "rEq"},
			vals: []float64{1.2e7, 0.1, 0.9, 0.5, 0.3, 0.4, 3600, 3.986e14, 1.08e-3, 6.378e6}, std: []float64{0, 0, 0, 0, 0, 0, 1, 0, 0, 0},
			multi: "Raan", retP: "ClassicalPropagated[T]", retU: "ClassicalU[T]",
			prop: func(v, s []float64) (U, error) {
				r, err := orbit.PropagateJ2SecularPropagate(v, s, nil)
				return r.Raan.Output, err
			},
			u: func(m []M) (U, error) {
				r, err := orbit.PropagateJ2SecularU(m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8], m[9])
				return r.Raan, err
			},
		},
	}
}

func main() {
	specs := append(append(append(seamSpecs(), j2Specs()...), smoothSpecs()...), append(remainingSpecs(), longitudeSpecs()...)...)
	raw, err := os.ReadFile("README.md")
	if err != nil {
		panic(err)
	}
	doc := string(raw)
	var index, body strings.Builder
	for i := range specs {
		s := &specs[i]
		for _, kind := range []string{"U", "Propagate"} {
			if strings.Contains(doc, "### "+s.name+kind+"\n") {
				continue
			}
			fmt.Fprintf(&index, "- [%s%s](#%s)\n", s.name, kind, strings.ToLower(s.name+kind))
			body.WriteString(section(s, kind))
		}
	}
	anchor := "- [Norm](#norm)\n"
	doc = strings.Replace(doc, anchor, anchor+index.String(), 1)
	marker := "### Checkout — no Go release"
	i := strings.Index(doc, marker)
	if i < 0 {
		panic("marker")
	}
	doc = doc[:i] + body.String() + doc[i:]
	root, err := os.OpenRoot(".")
	if err != nil {
		panic(err)
	}
	out, err := root.Create("README.md")
	if err != nil {
		panic(err)
	}
	if _, err := out.WriteString(doc); err != nil {
		panic(err)
	}
	if err := out.Close(); err != nil {
		panic(err)
	}
}

func floats(v []float64) string {
	parts := make([]string, len(v))
	for i, x := range v {
		parts[i] = fmt.Sprint(x)
	}
	return "[]float64{" + strings.Join(parts, ", ") + "}"
}

func section(s *spec, kind string) string {
	var b strings.Builder
	n := len(s.params)
	fn := s.name + kind
	ret := "Uncertain[T]"
	if kind == "Propagate" {
		ret = "Propagated[T]"
	}
	if s.multi != "" && kind == "U" {
		ret = s.retU
	} else if s.multi != "" {
		ret = s.retP
	}
	fmt.Fprintf(&b, "### %s\n", fn)
	if kind == "U" {
		fmt.Fprintf(&b, "**In plain words:** Gives the result of `%s` with its standard deviation, for measured inputs.\n", s.name)
	} else {
		fmt.Fprintf(&b, "**In plain words:** Gives the result of `%s`, its standard deviation and its gradient.\n", s.name)
	}
	call := fmt.Sprintf("func %s[T Float](values, stdDev []T, correlation [][]T) (%s, error)", fn, ret)
	if kind == "U" {
		call = fmt.Sprintf("func %s[T Float](%s Measured[T]) (%s, error)", fn, strings.Join(s.params, ", "), ret)
		if s.revs {
			call = fmt.Sprintf("func %s[T Float](r, phase Measured[T], revs uint32, mu Measured[T]) (%s, error)", fn, ret)
		}
	} else if s.revs {
		call = fmt.Sprintf("func %s[T Float](values []T, revs uint32, stdDev []T, correlation [][]T) (%s, error)", fn, ret)
	}
	fmt.Fprintf(&b, "**Call:** `%s` **Inputs:**\n| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n", call)
	if kind == "U" {
		fmt.Fprintf(&b, "| `%s` | `Measured[T]` | as the plain call | value and deviation, in plain order | deviation finite, at least 0. |\n", strings.Join(s.params, "`, `"))
	} else {
		fmt.Fprintf(&b, "| `values`, `stdDev`, `correlation` | `[]T`, `[][]T` | as the plain call | %d values, %d deviations, `nil` for independent inputs | deviations at least 0; matrix symmetric, unit diagonal. |\n", n, n)
	}
	b.WriteString("**Result:** `" + ret + "`, the plain value bit for bit; a seam gives a warning, or `Err` on an output without a deviation. **Errors:** `*InvalidInputError`, `*BadStdDevError`, `*BadCorrelationError` (`ErrInvalidInput`), `*UnavailableError` (`ErrNoValue`). **Method:** exact derivative of the plain relation; a seam within 2 deviations gives near_limit or no value. **Example:**\n")
	var out U
	var err error
	b.WriteString("```go\n")
	field := ""
	if s.multi != "" {
		field = "." + s.multi
	}
	if kind == "U" {
		ms := make([]M, n)
		args := make([]string, 0, n+1)
		for i := range ms {
			ms[i] = M{Value: s.vals[i], StdDev: s.std[i]}
			args = append(args, fmt.Sprintf("orbit.Measured[float64]{Value: %v, StdDev: %v}", s.vals[i], s.std[i]))
			if s.revs && i == 1 {
				args = append(args, "2")
			}
		}
		out, err = s.u(ms)
		fmt.Fprintf(&b, "r, _ := orbit.%s(%s); fmt.Printf(\"%%v\\n\", r%s)\n", fn, strings.Join(args, ", "), field)
	} else {
		out, err = s.prop(s.vals, s.std)
		revs := ""
		if s.revs {
			revs = ", 2"
		}
		fmt.Fprintf(&b, "r, _ := orbit.%s(%s%s, %s, nil); fmt.Printf(\"%%v\\n\", r%s.Output)\n", fn, floats(s.vals), revs, floats(s.std), field)
	}
	if err != nil {
		panic(fn + ": " + err.Error())
	}
	fmt.Fprintf(&b, "```\n```text\n%v\n```\n", out)
	return b.String()
}
