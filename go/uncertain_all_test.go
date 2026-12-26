package orbit

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// Scenario: Each function with an uncertainty form in C has one in Go (reference replay).
// moreRunners lists the functions added by the all-functions task.
func moreRunners() map[string]replayRunner {
	m := map[string]replayRunner{}
	m["true_at_radius"] = func(v []float64) (float64, float64, []float64, error) {
		p, err := TrueAtRadiusPropagate(v, std(3), nil)
		pl, perr := TrueAtRadius(v[0], v[1], v[2])
		return fromProp(p, err, pl, perr)
	}
	names := []string{"big_l", "big_g", "big_h", "l", "g", "h"}
	for k, n := range names {
		m["delaunay:"+n] = func(v []float64) (float64, float64, []float64, error) {
			d, err := ClassicalToDelaunayPropagate(v, std(7), nil)
			pl, perr := ClassicalToDelaunay(Classical[float64]{P: v[0], E: v[1], I: v[2], Raan: v[3], Argp: v[4], Nu: v[5]}, v[6])
			if perr != nil || err != nil {
				return 0, 0, nil, errJoin(perr, err)
			}
			p := []Propagated[float64]{d.BigL, d.BigG, d.BigH, d.L, d.G, d.H}[k]
			return p.Output.Value, []float64{pl.BigL, pl.BigG, pl.BigH, pl.L, pl.G, pl.H}[k], p.Gradient, nil
		}
	}
	for k, n := range []string{"p", "e", "i", "raan", "argp", "nu"} {
		m["delaunay_inverse:"+n] = func(v []float64) (float64, float64, []float64, error) {
			d, err := DelaunayToClassicalPropagate(v, std(7), nil)
			pl, perr := DelaunayToClassical(Delaunay[float64]{BigL: v[0], BigG: v[1], BigH: v[2], L: v[3], G: v[4], H: v[5]}, v[6])
			if perr != nil || err != nil {
				return 0, 0, nil, errJoin(perr, err)
			}
			p := []Propagated[float64]{d.P, d.E, d.I, d.Raan, d.Argp, d.Nu}[k]
			return p.Output.Value, []float64{pl.P, pl.E, pl.I, pl.Raan, pl.Argp, pl.Nu}[k], p.Gradient, nil
		}
	}
	moreExtra(m)
	return m
}

func init() {
	moreExtra = func(m map[string]replayRunner) {
		add := func(name string, n int, prop func([]float64, []float64, [][]float64) (Propagated[float64], error), plain func([]float64) (float64, error)) {
			m[name] = func(v []float64) (float64, float64, []float64, error) {
				p, err := prop(v, std(n), nil)
				pl, perr := plain(v)
				return fromProp(p, err, pl, perr)
			}
		}
		add("mean_longitude_from_true", 3, MeanLongitudeFromTruePropagate[float64], func(v []float64) (float64, error) { return MeanLongitudeFromTrue(v[0], v[1], v[2]) })
		add("eccentric_longitude_from_mean", 3, EccentricLongitudeFromMeanPropagate[float64], func(v []float64) (float64, error) { return EccentricLongitudeFromMean(v[0], v[1], v[2]) })
		add("true_longitude_from_mean", 3, TrueLongitudeFromMeanPropagate[float64], func(v []float64) (float64, error) { return TrueLongitudeFromMean(v[0], v[1], v[2]) })
		add("universal_anomaly", 5, UniversalAnomalyPropagate[float64], func(v []float64) (float64, error) { return UniversalAnomaly(v[0], v[1], v[2], v[3], v[4]) })
	}
}

var moreExtra func(map[string]replayRunner)

// Scenario: equinoctial_to_state gradient against central differences; the wrap of a longitude is unavailable.
func TestEquinoctialToStateAndWrapUncertain(t *testing.T) {
	v := []float64{1.0, 0.1, 0.05, 0.2, 0.1, 0.7, 1.0}
	s := []float64{0.01, 0.01, 0, 0, 0, 0.01, 0}
	flat := func(x []float64) [6]float64 {
		st, err := EquinoctialToState(Equinoctial[float64]{P: x[0], F: x[1], G: x[2], H: x[3], K: x[4], L: x[5]}, x[6])
		if err != nil {
			t.Fatal(err)
		}
		return [6]float64{st.R[0], st.R[1], st.R[2], st.V[0], st.V[1], st.V[2]}
	}
	got, err := EquinoctialToStatePropagate(v, s, nil)
	if err != nil {
		t.Fatal(err)
	}
	plain := flat(v)
	for k, o := range []Propagated[float64]{got.R[0], got.R[1], got.R[2], got.V[0], got.V[1], got.V[2]} {
		if math.Float64bits(o.Output.Value) != math.Float64bits(plain[k]) {
			t.Fatalf("output %d value bits differ", k)
		}
		for j := range v {
			h := 1e-6
			a, b := append([]float64(nil), v...), append([]float64(nil), v...)
			a[j] += h
			b[j] -= h
			fd := (flat(a)[k] - flat(b)[k]) / (2 * h)
			if math.Abs(fd-o.Gradient[j]) > 1e-7*(1+math.Abs(fd)) {
				t.Fatalf("output %d input %d: gradient %v finite difference %v", k, j, o.Gradient[j], fd)
			}
		}
	}
	x := func(a float64) Measured[float64] { return Measured[float64]{a, 0} }
	if _, err := EquinoctialToStateU(Measured[float64]{1, 0.01}, x(0.1), x(0.05), x(0.2), x(0.1), x(0.7), x(1)); err != nil {
		t.Fatal(err)
	}
}

// Scenario: longitude seam and near-limit, universal anomaly correlation and near-limit.
func TestLongitudeAndUniversalDiagnostics(t *testing.T) {
	x := func(a float64) Measured[float64] { return Measured[float64]{a, 0} }
	// Seam: the mean longitude is within 2 std of the wrap at 2 pi.
	_, err := TrueLongitudeFromMeanU(x(0), x(0), Measured[float64]{0.001, 0.01})
	var unavailable *UnavailableError
	if !errors.As(err, &unavailable) {
		t.Fatalf("seam error: %v", err)
	}
	// Near-limit: hypot(f, g) near 1.
	n, err := MeanLongitudeFromTrueU(Measured[float64]{0.9, 0.05}, x(0.2), x(1.0))
	if err != nil || n.Warning == nil || n.Warning.Kind != WarningNearLimit {
		t.Fatalf("near-limit %v %v", n, err)
	}
	// Correlated universal anomaly.
	uv := []float64{1, 0.3, 1, 0.7, 1}
	us := []float64{0.01, 0.01, 0, 0.01, 0}
	c := [][]float64{{1, 0.7, 0, 0, 0}, {0.7, 1, 0, 0, 0}, {0, 0, 1, 0, 0}, {0, 0, 0, 1, 0}, {0, 0, 0, 0, 1}}
	a, err := UniversalAnomalyPropagate(uv, us, nil)
	b, err2 := UniversalAnomalyPropagate(uv, us, c)
	if err != nil || err2 != nil || a.Output.StdDev == b.Output.StdDev {
		t.Fatalf("universal correlation %v %v", err, err2)
	}
	near, err := UniversalAnomalyU(Measured[float64]{0.01, 0.01}, x(0.3), x(1), x(0.7), x(1))
	if err != nil || near.Warning == nil {
		t.Fatalf("universal near-limit %v %v", near, err)
	}
}

func errJoin(a, b error) error {
	if a != nil {
		return a
	}
	return b
}

func TestMoreReferenceReplay(t *testing.T) {
	raw, err := os.ReadFile(repoPath(t, "tests/data/uncertain_reference.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	runners, rows := moreRunners(), 0
	for _, line := range strings.Split(string(raw), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		run, ok := runners[f[0]]
		if !ok {
			continue
		}
		slot, perr := strconv.Atoi(f[1])
		if perr != nil {
			t.Fatal(perr)
		}
		var v []float64
		for _, s := range strings.Split(f[2], ",") {
			x, perr := strconv.ParseFloat(s, 64)
			if perr != nil {
				t.Fatal(perr)
			}
			v = append(v, x)
		}
		want, perr := strconv.ParseFloat(f[3], 64)
		if perr != nil {
			t.Fatal(perr)
		}
		wantD, perr := strconv.ParseFloat(f[4], 64)
		if perr != nil {
			t.Fatal(perr)
		}
		value, plain, g, err := run(v)
		if err != nil {
			t.Fatalf("%s %v: %v", f[0], v, err)
		}
		if math.Float64bits(value) != math.Float64bits(plain) || !closeTo(value, want) || !closeTo(g[slot], wantD) {
			t.Fatalf("%s %v slot %d: value %v plain %v want %v; d %v want %v", f[0], v, slot, value, plain, want, g[slot], wantD)
		}
		rows++
	}
	if rows < 59 {
		t.Fatalf("rows replayed: %d", rows)
	}
}

// Scenario: classical_to_state gradient against central differences, correlated case, near-limit case.
func TestClassicalToStateUncertain(t *testing.T) {
	v := []float64{1.0, 0.1, 0.5, 0.3, 0.2, 0.4, 1.0}
	s := []float64{0.01, 0.02, 0.01, 0.01, 0.01, 0.01, 0.0}
	flat := func(x []float64) [6]float64 {
		st, err := ClassicalToState(Classical[float64]{P: x[0], E: x[1], I: x[2], Raan: x[3], Argp: x[4], Nu: x[5]}, x[6])
		if err != nil {
			t.Fatal(err)
		}
		return [6]float64{st.R[0], st.R[1], st.R[2], st.V[0], st.V[1], st.V[2]}
	}
	corr := make([][]float64, 7)
	for i := range corr {
		corr[i] = make([]float64, 7)
		corr[i][i] = 1
	}
	corr[0][1], corr[1][0] = 0.5, 0.5
	got, err := ClassicalToStatePropagate(v, s, corr)
	if err != nil {
		t.Fatal(err)
	}
	outs := []Propagated[float64]{got.R[0], got.R[1], got.R[2], got.V[0], got.V[1], got.V[2]}
	plain := flat(v)
	for k, o := range outs {
		if math.Float64bits(o.Output.Value) != math.Float64bits(plain[k]) {
			t.Fatalf("output %d value bits differ", k)
		}
		for j := range v {
			h := 1e-6
			a, b := append([]float64(nil), v...), append([]float64(nil), v...)
			a[j] += h
			b[j] -= h
			fd := (flat(a)[k] - flat(b)[k]) / (2 * h)
			if math.Abs(fd-o.Gradient[j]) > 1e-7*(1+math.Abs(fd)) {
				t.Fatalf("output %d input %d: gradient %v finite difference %v", k, j, o.Gradient[j], fd)
			}
		}
		if !(o.Output.StdDev > 0) {
			t.Fatalf("output %d: std %v", k, o.Output.StdDev)
		}
	}
	// The correlation changes the variance of an output that depends on p and e.
	ind, perr := ClassicalToStatePropagate(v, s, nil)
	if perr != nil {
		t.Fatal(perr)
	}
	if ind.R[0].Output.StdDev == got.R[0].Output.StdDev {
		t.Fatal("correlation had no effect")
	}
	// Near-limit: e within 2 std of 0.
	near, err := ClassicalToStateU(Measured[float64]{1, 0.01}, Measured[float64]{0.01, 0.01}, Measured[float64]{0.5, 0}, Measured[float64]{0.3, 0}, Measured[float64]{0.2, 0}, Measured[float64]{0.4, 0}, Measured[float64]{1, 0})
	if err != nil {
		t.Fatal(err)
	}
	if near.R[0].Warning == nil || near.R[0].Warning.Kind != WarningNearLimit {
		t.Fatalf("no near_limit warning: %v", near.R[0])
	}
}

// Scenario: true_at_radius and the Delaunay forms: correlated, near-limit and the U form.
func TestTrueAtRadiusAndDelaunayUncertain(t *testing.T) {
	corr := [][]float64{{1, 0.6, 0}, {0.6, 1, 0}, {0, 0, 1}}
	ind, err := TrueAtRadiusPropagate([]float64{1, 0.5, 1.2}, []float64{0.01, 0.01, 0.01}, nil)
	if err != nil {
		t.Fatal(err)
	}
	cor, err := TrueAtRadiusPropagate([]float64{1, 0.5, 1.2}, []float64{0.01, 0.01, 0.01}, corr)
	if err != nil {
		t.Fatal(err)
	}
	if ind.Output.StdDev == cor.Output.StdDev {
		t.Fatal("correlation had no effect")
	}
	u, err := TrueAtRadiusU(Measured[float64]{1, 0.01}, Measured[float64]{0.5, 0.01}, Measured[float64]{1.2, 0.01})
	if err != nil || math.Float64bits(u.StdDev) != math.Float64bits(ind.Output.StdDev) {
		t.Fatalf("U form %v %v", u, err)
	}
	// r at the edge of the reachable radii: warning near_limit on r.
	edge, err := TrueAtRadiusU(Measured[float64]{1, 0}, Measured[float64]{0.5, 0}, Measured[float64]{1.99, 0.01})
	if err != nil || edge.Warning == nil || edge.Warning.Input != "r" {
		t.Fatalf("edge %v %v", edge, err)
	}
	if _, err = TrueAtRadiusPropagate([]float64{1, 0.5}, []float64{0, 0}, nil); err == nil {
		t.Fatal("short input accepted")
	}
	d, err := ClassicalToDelaunayU(Measured[float64]{1.3, 0.01}, Measured[float64]{0.2, 0.01}, Measured[float64]{0.7, 0}, Measured[float64]{0.5, 0}, Measured[float64]{0.9, 0}, Measured[float64]{1.1, 0}, Measured[float64]{1, 0})
	if err != nil || !(d.BigL.StdDev > 0) || d.G.StdDev != 0 {
		t.Fatalf("delaunay U %v %v", d, err)
	}
	c, err := DelaunayToClassicalU(Measured[float64]{1.4, 0.01}, Measured[float64]{1.2, 0}, Measured[float64]{0.5, 0}, Measured[float64]{0.8, 0}, Measured[float64]{0.3, 0}, Measured[float64]{0.6, 0}, Measured[float64]{1, 0})
	if err != nil || !(c.E.StdDev > 0) {
		t.Fatalf("inverse U %v %v", c, err)
	}
	// big_g close to big_l: near_limit.
	n, err := DelaunayToClassicalU(Measured[float64]{1.4, 0.01}, Measured[float64]{1.39, 0.01}, Measured[float64]{0.5, 0}, Measured[float64]{0.8, 0}, Measured[float64]{0.3, 0}, Measured[float64]{0.6, 0}, Measured[float64]{1, 0})
	if err != nil || n.E.Warning == nil {
		t.Fatalf("near-limit %v %v", n, err)
	}
}
