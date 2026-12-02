package orbit

import "testing"

func TestClassicalAndEquinoctialArePlainData(t *testing.T) {
	s := State[float64]{R: [3]float64{1, 0, 0}, V: [3]float64{0, 1, 0}}
	if s2 := s; s2 != s {
		t.Fatal("State")
	}
	c := Classical[float32]{P: 1}
	if c2 := c; c2 != c || c.E != 0 || c.Nu != 0 {
		t.Fatal("Classical")
	}
	q := Equinoctial[float64]{P: 1}
	if q2 := q; q2 != q || q.L != 0 {
		t.Fatal("Equinoctial")
	}
	l := Lambert[float64]{V2: [3]float64{1, 1, 1}}
	if l.V1 == l.V2 {
		t.Fatal("Lambert")
	}
}

func TestHohmannBiEllipticJ2RatesArePlainData(t *testing.T) {
	h := Hohmann[float64]{Dv1: 1, Dv2: 2, Tof: 3}
	if h2 := h; h2 != h || h.Tof != 3 {
		t.Fatal("Hohmann")
	}
	b := BiElliptic[float64]{Dv1: 1, Dv2: 2, Dv3: -1, Tof: 3}
	if b2 := b; b2 != b || b.Dv3 != -1 {
		t.Fatal("BiElliptic")
	}
	j := J2Rates[float64]{RaanDot: -1, ArgpDot: 1, MeanAnomalyDot: 2}
	if j2 := j; j2 != j || j.MeanAnomalyDot != 2 {
		t.Fatal("J2Rates")
	}
}

func TestDirectionString(t *testing.T) {
	if DirectionPrograde == DirectionRetrograde {
		t.Fatal("directions differ")
	}
	if DirectionPrograde.String() != "Prograde" || DirectionRetrograde.String() != "Retrograde" || Direction(7).String() != "Direction(?)" {
		t.Fatal("String")
	}
}
