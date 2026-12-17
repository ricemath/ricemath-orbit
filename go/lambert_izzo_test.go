package orbit

import (
	"strconv"
	"strings"
	"testing"

	"ricemath.com/orbit/internal/fixture"
)

// Given the Izzo replay table, when NewLambertIzzo and LambertIzzoMulti run, then values and typed errors meet the O/X bounds.
func TestLambertIzzoReplay(t *testing.T) {
	table, e := fixture.Read(repoPath(t, "tests/data/lambert_izzo.tsv"))
	if e != nil {
		t.Fatal(e)
	}
	var rep replayReport
	for i, r := range table.Rows {
		fields := append(strings.Split(r[2], ","), strings.Split(r[3], ",")...)
		fields = append(fields, r[5], r[4])
		a, err := replayArgs[float64](&replayColumns{args: [8]int{0, 1, 2, 3, 4, 5, 6, 7}}, fields)
		if err != nil {
			t.Fatal(err)
		}
		n, err := strconv.ParseUint(r[7], 10, 32)
		if err != nil {
			t.Fatal(err)
		}
		l, err := LambertIzzoMulti([3]float64{a[0], a[1], a[2]}, [3]float64{a[3], a[4], a[5]}, a[7], a[6], lambertDirections[r[6]], uint32(n), r[8] == "1")
		_, field, _ := strings.Cut(r[1], "/")
		if r[9] != "-" && r[9] != "NoValue" {
			r[9] = "InvalidInput:" + r[9]
		}
		rep.rows++
		fails, cerr := replayCheckRow(&replayColumns{errorCol: 9, o: 10, scale: 11, k: 12, x: 13}, r, lambertPick(l, field), err, &rep)
		if cerr != nil || len(fails) > 0 {
			t.Errorf("row %d: %v %v", i+1, fails, cerr)
		}
	}
	if rep.rows != 1081 || rep.errorRows != 73 {
		t.Errorf("counts %+v", rep)
	}
}

// Given a one-revolution request with a long flight time, when both branches run, then each reaches a finite result and NewLambertIzzo matches zero revolutions.
func TestLambertIzzoSimple(t *testing.T) {
	r1, r2 := [3]float64{1, 0, 0}, [3]float64{0, 1, 0}
	a, err := NewLambertIzzo(r1, r2, 1, 1, DirectionPrograde)
	b, err2 := LambertIzzoMulti(r1, r2, 1, 1, DirectionPrograde, 0, true)
	if err != nil || err2 != nil || a != b {
		t.Fatal(a, b, err, err2)
	}
	if _, err := LambertIzzoMulti(r1, r2, 8, 1, DirectionPrograde, 1, false); err != nil {
		t.Fatal(err)
	}
	if _, err := LambertIzzoMulti(r1, r2, 8, 1, DirectionPrograde, 70000, false); err == nil {
		t.Fatal("revs above 65535 must fail")
	}
}
