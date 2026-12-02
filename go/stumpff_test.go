package orbit

import (
	"testing"
)

func stumpffReplay[T Float](t *testing.T) {
	t.Helper()
	counts := make([][2]int, 0, 2)
	for _, f := range []struct {
		name string
		call func(T) (T, error)
	}{{"stumpff_c2", StumpffC2[T]}, {"stumpff_c3", StumpffC3[T]}} {
		r := replay(t, f.name, func(_, _ string, a []T) (T, error) { return f.call(a[0]) })
		counts = append(counts, [2]int{r.rows, r.errorRows})
	}
	want := [][2]int{{40, 6}, {40, 5}}
	if is32[T]() {
		want = [][2]int{{41, 12}, {41, 10}}
	}
	checkCounts(t, counts, want)
}
func TestStumpffReplay(t *testing.T) { stumpffReplay[float64](t); stumpffReplay[float32](t) }
