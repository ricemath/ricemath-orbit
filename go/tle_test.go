package orbit

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// Given generated TLE rows, when both functions run, then all fields and named errors match Rust's tolerance.
func TestTleReference(t *testing.T) {
	counts := [3]int{}
	for _, line := range strings.Split(string(repoFile(t, "tests/data/tle.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		if f[0] == "tle_checksum" {
			want, err := strconv.Atoi(f[3])
			if err != nil {
				t.Fatal(err)
			}
			if int(TleChecksum(f[2])) != want {
				t.Fatal(line)
			}
			counts[2]++
			continue
		}
		got, err := ParseTle(f[2], f[3])
		if f[1] != "-" {
			var bad *InvalidInputError
			if !errors.As(err, &bad) || bad.Name != f[1] {
				t.Fatalf("%s: %v", line, err)
			}
			counts[1]++
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		values := []float64{float64(got.Satnum), float64(got.EpochYear), got.EpochDay, got.Ndot, got.Nddot, got.Bstar, got.Eccentricity, got.Inclination, got.Raan, got.ArgPerigee, got.MeanAnomaly, got.MeanMotion, float64(got.RevNumber), float64(got.ElementNumber)}
		for i, value := range values {
			want, e := strconv.ParseFloat(f[4+i], 64)
			if e != nil {
				t.Fatal(e)
			}
			if math.Abs(value-want) > 2.3e-16*math.Abs(want) {
				t.Fatalf("field %d: %g vs %g", i, value, want)
			}
		}
		if got.Classification != f[2][7] || got.Designator != f[2][9:17] || got.EphemerisType != f[2][62]-'0' {
			t.Fatal("text fields")
		}
		counts[0]++
	}
	if counts != [3]int{80, 26, 40} {
		t.Fatal(counts)
	}
}

func TestTleInvalidAndExample(t *testing.T) {
	if TleChecksum("1 -5-") != 8 {
		t.Fatal("checksum example")
	}
	if _, err := ParseTle("1", "2"); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
}
