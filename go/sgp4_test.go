package orbit

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func sgp4Sample(t *testing.T) Tle {
	t.Helper()
	tle, err := ParseTle("1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753",
		"2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667")
	if err != nil {
		t.Fatal(err)
	}
	return tle
}

func sgp4Num(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// Given the published near-Earth vectors, when propagated, then TEME matches at the Rust bound.
func TestSgp4Reference(t *testing.T) {
	count := 0
	sats := map[uint32]bool{}
	for _, line := range strings.Split(string(repoFile(t, "tests/data/sgp4.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		if f[0] != "sgp4_propagate" {
			continue
		}
		tle := sgp4Sample(t)
		sat, perr := strconv.ParseUint(f[2], 10, 32)
		if perr != nil {
			t.Fatal(perr)
		}
		tle.Satnum = uint32(sat)
		tle.Inclination, tle.Raan = sgp4Num(t, f[3]), sgp4Num(t, f[4])
		tle.Eccentricity = sgp4Num(t, f[5]) * 1e-7
		tle.ArgPerigee, tle.MeanAnomaly = sgp4Num(t, f[6]), sgp4Num(t, f[7])
		tle.MeanMotion, tle.Bstar = sgp4Num(t, f[8]), sgp4Num(t, f[9])
		model, err := Sgp4Init(tle, Wgs72)
		if err != nil {
			t.Fatal(err)
		}
		tm := sgp4Num(t, f[10])
		st, err := Sgp4Propagate(model, tm)
		if err != nil {
			t.Fatalf("%d at %g: %v", sat, tm, err)
		}
		for k := range 3 {
			if d := math.Abs(st.R[k] - sgp4Num(t, f[11+k])); d > sgp4Num(t, f[17]) {
				t.Fatalf("%d t=%g r%d error %g", sat, tm, k, d)
			}
			if d := math.Abs(st.V[k] - sgp4Num(t, f[14+k])); d > sgp4Num(t, f[18]) {
				t.Fatalf("%d t=%g v%d error %g", sat, tm, k, d)
			}
		}
		count++
		sats[tle.Satnum] = true
	}
	if count <= 100 || len(sats) != 9 {
		t.Fatalf("replayed %d vectors, %d satellites", count, len(sats))
	}
}

// Given invalid inputs, when initialized or propagated, then the named error is returned.
func TestSgp4Errors(t *testing.T) {
	kind := func(err error) Sgp4Kind {
		var e *Sgp4Error
		if !errors.As(err, &e) {
			t.Fatalf("not an Sgp4Error: %v", err)
		}
		return e.Kind
	}
	for _, e := range []float64{-0.1, 1, math.NaN(), math.Inf(1)} {
		tle := sgp4Sample(t)
		tle.Eccentricity = e
		_, err := Sgp4Init(tle, Wgs72)
		if kind(err) != Sgp4EccentricityOutOfRange || !errors.Is(err, ErrInvalidInput) {
			t.Fatal(e, err)
		}
	}
	tle := sgp4Sample(t)
	tle.MeanMotion = -1
	if _, err := Sgp4Init(tle, Wgs72); kind(err) != Sgp4NegativeMeanMotion {
		t.Fatal(err)
	}
	tle.MeanMotion = 1
	if _, err := Sgp4Init(tle, Wgs72); kind(err) != Sgp4DeepSpaceNotSupported {
		t.Fatal(err)
	}
	tle = sgp4Sample(t)
	tle.Raan = math.Inf(1)
	if _, err := Sgp4Init(tle, Wgs72); kind(err) != Sgp4InvalidInput {
		t.Fatal(err)
	}
	model, err := Sgp4Init(sgp4Sample(t), Wgs72)
	if err != nil {
		t.Fatal(err)
	}
	for _, tm := range []float64{math.NaN(), math.Inf(1)} {
		if _, perr := Sgp4Propagate(model, tm); kind(perr) != Sgp4InvalidInput {
			t.Fatal(perr)
		}
	}
	tle = sgp4Sample(t)
	tle.MeanMotion, tle.Eccentricity = 20, 0
	model, err = Sgp4Init(tle, Wgs72)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := Sgp4Propagate(model, 0); kind(err) != Sgp4DecayedSatellite || !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}
