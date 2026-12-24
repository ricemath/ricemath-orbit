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

func u1(f func([]M) (U, error)) func(m []M) (U, error) { return f }

func main() {
	z := []float64{0, 0, 0, 0, 0, 0}
	j2v := []float64{1.3, 0.1, 0.5, 1.0, 0.001, 0.7}
	j2s := []float64{1e-6, 0, 0, 0, 0, 0}
	j2p := []string{"a", "e", "i", "mu", "j2", "rEq"}
	specs := []spec{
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
	_ = z
	raw, err := os.ReadFile("README.md")
	if err != nil {
		panic(err)
	}
	doc := string(raw)
	if strings.Contains(doc, "### StumpffC2U\n") {
		panic("sections exist")
	}
	var index, body strings.Builder
	for _, s := range specs {
		for _, kind := range []string{"U", "Propagate"} {
			index.WriteString(fmt.Sprintf("- [%s%s](#%s)\n", s.name, kind, strings.ToLower(s.name+kind)))
			body.WriteString(section(s, kind))
		}
	}
	anchor := "- [NewHohmannPropagate](#newhohmannpropagate)\n"
	doc = strings.Replace(doc, anchor, anchor+index.String(), 1)
	marker := "### Checkout — no Go release"
	i := strings.Index(doc, marker)
	if i < 0 {
		panic("marker")
	}
	doc = doc[:i] + body.String() + doc[i:]
	if err := os.WriteFile("README.md", []byte(doc), 0o644); err != nil {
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

func section(s spec, kind string) string {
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
	fmt.Fprintf(&b, "### %s\n\n", fn)
	if kind == "U" {
		fmt.Fprintf(&b, "**In plain words:** Gives the result of `%s` with its standard deviation. Use it when each input is a measured number with a standard deviation.\n\n", s.name)
	} else {
		fmt.Fprintf(&b, "**In plain words:** Gives the result of `%s`, its standard deviation and its gradient. Use it when you need the partial derivative for each input too.\n\n", s.name)
	}
	var call string
	if kind == "U" {
		ps := make([]string, 0, n+1)
		for i, p := range s.params {
			if s.revs && i == 2 {
				ps = append(ps, "revs uint32")
			}
			ps = append(ps, p)
		}
		sig := strings.Join(ps, ", ")
		sig = strings.Replace(sig, ", revs uint32, ", " Measured[T], revs uint32, ", 1)
		call = fmt.Sprintf("func %s[T Float](%s Measured[T]) (%s, error)", fn, strings.Replace(sig, "revs uint32", "revs uint32", 1), ret)
		if s.revs {
			call = fmt.Sprintf("func %s[T Float](r, phase Measured[T], revs uint32, mu Measured[T]) (%s, error)", fn, ret)
		} else if n > 1 {
			call = fmt.Sprintf("func %s[T Float](%s Measured[T]) (%s, error)", fn, strings.Join(s.params, ", "), ret)
		}
	} else if s.revs {
		call = fmt.Sprintf("func %s[T Float](values []T, revs uint32, stdDev []T, correlation [][]T) (%s, error)", fn, ret)
	} else {
		call = fmt.Sprintf("func %s[T Float](values, stdDev []T, correlation [][]T) (%s, error)", fn, ret)
	}
	fmt.Fprintf(&b, "**Call:** `%s`\n\n**Inputs:**\n\n| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n", call)
	if kind == "U" {
		for _, p := range s.params {
			fmt.Fprintf(&b, "| `%s` | `Measured[T]` | as the plain call | value and standard deviation of the input `%s` of `%s` | as the plain call needs. The standard deviation is finite and at least 0. |\n", p, p, s.name)
		}
		if s.revs {
			b.WriteString("| `revs` | `uint32` | 1 | whole number of orbits, never differentiated | greater than 0. |\n")
		}
	} else {
		fmt.Fprintf(&b, "| `values` | `[]T` | plain call | one value for each input, in the order of the plain call | %d entries, each as the plain call needs. |\n", n)
		if s.revs {
			b.WriteString("| `revs` | `uint32` | 1 | whole number of orbits, never differentiated | greater than 0. |\n")
		}
		fmt.Fprintf(&b, "| `stdDev` | `[]T` | same as `values` | one standard deviation for each input | %d entries, finite and at least 0. |\n", n)
		b.WriteString("| `correlation` | `[][]T` | 1 | correlation of the inputs, or `nil` for independent inputs | square, symmetric, unit diagonal, positive semidefinite. |\n")
	}
	b.WriteString("\n")
	switch {
	case s.multi != "" && kind == "U":
		b.WriteString("**Result:** `" + ret + "`. Each output holds the value, the standard deviation and the warning. The value is the plain result bit for bit. An output without a correct deviation has `Err` set and NaN values.\n\n")
	case s.multi != "":
		b.WriteString("**Result:** `" + ret + "`. Each output is a `Propagated[T]` with the value, the standard deviation, the warning and the gradient for each input. An output without a correct deviation has `Err` set.\n\n")
	case kind == "U":
		b.WriteString("**Result:** `Uncertain[T]`. The value is the plain result bit for bit; the standard deviation uses the unit of the value. A warning is set when an input is close to the edge of its limits.\n\n")
	default:
		b.WriteString("**Result:** `Propagated[T]`. `Output` holds the value, the standard deviation and the warning; `Gradient` holds the partial derivative for each input, also for an exact input.\n\n")
	}
	b.WriteString("**Errors:**\n\n- `*InvalidInputError` (`ErrInvalidInput`): an input breaks its limits. Correct the named input.\n- `*BadStdDevError` (`ErrInvalidInput`): a standard deviation is negative, infinite or not a number.\n- `*BadCorrelationError` (`ErrInvalidInput`): the correlation matrix is not valid.\n- `*UnavailableError` (`ErrNoValue`): the output has no correct standard deviation, for example when it jumps within 2 standard deviations of the nominal point.\n\nCauses for this call: An input breaks the limits above, or a slope is not finite.\n\n")
	// Example: run the same call that the page shows.
	var out U
	var err error
	b.WriteString("**Example:**\n\n```go\n")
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
		fmt.Fprintf(&b, "r, err := orbit.%s(%s)\nif err != nil {\n\tpanic(err)\n}\n", fn, strings.Join(args, ", "))
		if s.multi != "" {
			fmt.Fprintf(&b, "fmt.Printf(\"%%v\\n\", r.%s)\n", s.multi)
		} else {
			b.WriteString("fmt.Printf(\"%v\\n\", r)\n")
		}
	} else {
		out, err = s.prop(s.vals, s.std)
		if s.revs {
			fmt.Fprintf(&b, "r, err := orbit.%s(%s, 2, %s, nil)\n", fn, floats(s.vals), floats(s.std))
		} else {
			fmt.Fprintf(&b, "r, err := orbit.%s(%s, %s, nil)\n", fn, floats(s.vals), floats(s.std))
		}
		b.WriteString("if err != nil {\n\tpanic(err)\n}\n")
		if s.multi != "" {
			fmt.Fprintf(&b, "fmt.Printf(\"%%v\\n\", r.%s.Output)\n", s.multi)
		} else {
			b.WriteString("fmt.Printf(\"%v\\n\", r.Output)\n")
		}
	}
	if err != nil {
		panic(fn + ": " + err.Error())
	}
	fmt.Fprintf(&b, "```\n\n```text\n%v\n```\n\n", out)
	b.WriteString("**Method:** Uses the exact derivative of the plain relation, with the result of the plain call. A seam inside 2 standard deviations gives the near_limit warning, or an unavailable output when the result jumps.\n\n")
	return b.String()
}
