package orbit

// dual is a forward-mode derivative number: a value and its partial
// derivatives with respect to the inputs. It follows dual.rs of the Rust crate.
type dual[T Float] struct {
	v T
	g []T
}

func dconst[T Float](n int, v T) dual[T] { return dual[T]{v, make([]T, n)} }

func dvar[T Float](n, i int, v T) dual[T] {
	d := dconst(n, v)
	d.g[i] = 1
	return d
}

func (a dual[T]) chain(v, slope T) dual[T] {
	g := make([]T, len(a.g))
	for i, x := range a.g {
		// A zero partial stays zero when the slope is infinite.
		if x != 0 {
			g[i] = x * slope
		}
	}
	return dual[T]{v, g}
}

func (a dual[T]) c(v T) dual[T] { return dconst(len(a.g), v) }

func (a dual[T]) add(b dual[T]) dual[T] {
	g := make([]T, len(a.g))
	for i := range g {
		g[i] = a.g[i] + b.g[i]
	}
	return dual[T]{a.v + b.v, g}
}

func (a dual[T]) sub(b dual[T]) dual[T] {
	g := make([]T, len(a.g))
	for i := range g {
		g[i] = a.g[i] - b.g[i]
	}
	return dual[T]{a.v - b.v, g}
}

func (a dual[T]) mul(b dual[T]) dual[T] {
	g := make([]T, len(a.g))
	for i := range g {
		g[i] = a.g[i]*b.v + a.v*b.g[i]
	}
	return dual[T]{a.v * b.v, g}
}

func (a dual[T]) div(b dual[T]) dual[T] {
	g := make([]T, len(a.g))
	for i := range g {
		g[i] = (a.g[i]*b.v - a.v*b.g[i]) / (b.v * b.v)
	}
	return dual[T]{a.v / b.v, g}
}

func (a dual[T]) neg() dual[T]       { return a.chain(-a.v, -1) }
func (a dual[T]) addC(k T) dual[T]   { return dual[T]{a.v + k, append([]T(nil), a.g...)} }
func (a dual[T]) mulC(k T) dual[T]   { return a.chain(a.v*k, k) }
func (a dual[T]) sqrt() dual[T]      { r := sqrt(a.v); return a.chain(r, 0.5/r) }
func (a dual[T]) sin() dual[T]       { return a.chain(sin(a.v), cos(a.v)) }
func (a dual[T]) cos() dual[T]       { return a.chain(cos(a.v), -sin(a.v)) }
func (a dual[T]) ln1p() dual[T]      { return a.chain(ln1p(a.v), 1/(1+a.v)) }
func (a dual[T]) expM1() dual[T]     { return a.chain(expM1(a.v), exp(a.v)) }
func (a dual[T]) acos() dual[T]      { return a.chain(acos(a.v), -1/sqrt(1-a.v*a.v)) }
func (a dual[T]) square() dual[T]    { return a.mul(a) }
func (a dual[T]) recip() dual[T]     { return a.c(1).div(a) }
func (a dual[T]) oneMinus() dual[T]  { return a.neg().addC(1) }
func (a dual[T]) pow32() dual[T]     { return a.mul(a.sqrt()) }
func (a dual[T]) absolute() dual[T] {
	if a.v < 0 {
		return a.neg()
	}
	return a.chain(abs(a.v), 1)
}

func (a dual[T]) atan2(x dual[T]) dual[T] {
	n := x.v*x.v + a.v*a.v
	g := make([]T, len(a.g))
	for i := range g {
		g[i] = (x.v*a.g[i] - a.v*x.g[i]) / n
	}
	return dual[T]{atan2(a.v, x.v), g}
}

func (a dual[T]) hypot(o dual[T]) dual[T] {
	h := hypot(a.v, o.v)
	g := make([]T, len(a.g))
	for i := range g {
		g[i] = (a.v*a.g[i] + o.v*o.g[i]) / h
	}
	return dual[T]{h, g}
}
