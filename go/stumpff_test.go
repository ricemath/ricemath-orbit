package orbit

import "testing"

func stumpffReplay[T Float](t *testing.T) {
	t.Helper()
	for n, f := range map[string]func(T) (T, error){"stumpff_c2": StumpffC2[T], "stumpff_c3": StumpffC3[T]} {
		replay(t, n, func(_, _ string, a []T) (T, error) { return f(a[0]) })
	}
}
func TestStumpffReplay(t *testing.T) { stumpffReplay[float64](t); stumpffReplay[float32](t) }
