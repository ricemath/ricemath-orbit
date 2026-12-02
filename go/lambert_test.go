package orbit

import (
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-orbit-rust/go/internal/fixture"
)

func lambertPick[T Float](l Lambert[T], field string) T {
	return [6]T{l.V1[0], l.V1[1], l.V1[2], l.V2[0], l.V2[1], l.V2[2]}[slices.Index([]string{"v1_x", "v1_y", "v1_z", "v2_x", "v2_y", "v2_z"}, field)]
}

func lambertDirection(s string) Direction {
	if s == "prograde" {
		return DirectionPrograde
	}
	return DirectionRetrograde
}

// Given generated tables, when both precisions run, then all values and typed errors meet O/X checks.
func TestNewLambertMultiMinEnergyParabolicTimeReplay(t *testing.T) {
	lambertReplay[float64](t, "")
	lambertReplay[float32](t, "_f32")
}

func lambertReplay[T Float](t *testing.T, suffix string) {
	t.Helper()
	rep := replay(t, "lambert", func(option, field string, a []T) (T, error) {
		l, e := NewLambert([3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}, a[6], a[7], lambertDirection(option))
		return lambertPick(l, field), e
	})
	if rep.rows != 164 || rep.errorRows != 32 {
		t.Fatalf("counts %+v", rep)
	}
	for _, name := range []string{"lambert_multi", "lambert_bounds"} {
		table, e := fixture.Read(filepath.Join("..", "tests", "data", name+suffix+".tsv"))
		if e != nil {
			t.Fatal(e)
		}
		rep = replayReport{}
		for i, r := range table.Rows {
			y, err := lambertDataValue[T](t, r)
			row := slices.Clone(r)
			if row[9] != "-" && row[9] != "NoValue" {
				row[9] = "InvalidInput:" + row[9]
			}
			rep.rows++
			fails, err := replayCheckRow(replayColumns{errorCol: 9, o: 10, scale: 11, k: 12, x: 13}, row, y, err, &rep)
			if err != nil {
				t.Fatal(err)
			}
			if len(fails) > 0 {
				t.Errorf("%s%s row %d: %v", name, suffix, i+1, fails)
			}
		}
		want := [2]int{174, 30}
		if name == "lambert_multi" {
			want = [2]int{1224, 72}
		}
		if rep.rows != want[0] || rep.errorRows != want[1] {
			t.Errorf("counts %+v", rep)
		}
		t.Logf("%s%s: rows %d errors %d X %d worst %.3g", name, suffix, rep.rows, rep.errorRows, rep.xRows, rep.worst)
	}
}

func lambertDataValue[T Float](t *testing.T, r []string) (T, error) {
	t.Helper()
	// The common parser rounds each input directly to the precision under test.
	fields := append(strings.Split(r[2], ","), strings.Split(r[3], ",")...)
	fields = append(fields, r[5])
	if r[4] != "-" {
		fields = append(fields, r[4])
	} else {
		fields = append(fields, "1")
	}
	a, e := replayArgs[T](replayColumns{args: [8]int{0, 1, 2, 3, 4, 5, 6, 7}}, fields)
	if e != nil {
		t.Fatal(e)
	}
	r1, r2, mu, d := [3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}, a[6], lambertDirection(r[6])
	switch r[0] {
	case "lambert_multi":
		n, err := strconv.ParseUint(r[7], 10, 32)
		if err != nil {
			t.Fatal(err)
		}
		l, err := LambertMulti(r1, r2, a[7], mu, d, uint32(n), r[8] == "1")
		_, field, _ := strings.Cut(r[1], "/")
		return lambertPick(l, field), err
	case "lambert_min_energy":
		axis, time, err := LambertMinEnergy(r1, r2, mu, d)
		if r[1] == "t_m" {
			return time, err
		}
		return axis, err
	default:
		return LambertParabolicTime(r1, r2, mu, d)
	}
}
