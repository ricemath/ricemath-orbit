# Methods of src/classical.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## classical_to_state

Calculates the position and velocity from the classical elements (p, e, i, raan, argp, nu).

Equation: r = p / (1 + e cos nu); the position is r times the unit vector rhat(raan, i, argp + nu) and the velocity is sqrt(mu/p) (e sin nu rhat + (1 + e cos nu) that), with that the unit vector turned 90 degrees in the orbit plane.

Steps: check the inputs; form d = 1 + e cos nu; reject d <= 0; form the perifocal components; turn them by the three rotations (raan about z, i about x, argp + nu in the plane). The parabola and the hyperbola use the same formulas.

Valid range: p, mu > 0; e >= 0; i in [0, pi]; angles finite. Errors: `InvalidInput` with the field name; `NoValue` beyond the asymptote (d <= 0).

Derivation. Start from two-body motion r'' = -mu r/|r|^3. The vector h = r x v is constant (d(r x v)/dt = r x r'' = 0), so the motion is in a plane. The vector ev = v x h/mu - r/|r| is constant: d(v x h)/dt = r'' x h = -(mu/r^3) r x (r x v) = (mu/r^3)(r^2 v - (r.v) r), and d(r/|r|)/dt = v/r - (r.v) r/r^3, whose difference is zero after division by mu. Then r.ev = (r.(v x h))/mu - r = h^2/mu - r, since r.(v x h) = h.(r x v) = h^2; with r.ev = r e cos nu (nu is the angle from ev to r) this is r (1 + e cos nu) = p with p = h^2/mu, the conic equation of the code, d = 1 + e cos nu. Velocity: the transverse part is h/r = sqrt(mu p)/r = sqrt(mu/p) (1 + e cos nu); the radial part is r' = (dr/dnu) nu' with nu' = h/r^2, dr/dnu = p e sin nu/d^2 = r^2 e sin nu/p, so r' = (h/p) e sin nu = sqrt(mu/p) e sin nu. In the orbit plane the unit vector rhat(nu) turns to that = d rhat/d nu. The plane and its axes come from the rotation Rz(raan) Rx(i) Rz(argp + nu) applied to the x axis: rhat = (cos raan cos u - sin raan cos i sin u, sin raan cos u + cos raan cos i sin u, sin i sin u) with u = argp + nu, and that is rhat with u replaced by u + pi/2. The code forms r = (p/d) rhat and v = sqrt(mu/p)(e sin nu rhat + d that). For e = 1 and e > 1 the same equations hold; d <= 0 is not on the conic and is rejected.

## state_to_classical

Calculates the classical elements from a position and a velocity.

Equation: h = r x v; p = h^2 / mu; i = atan2(hypot(hx, hy), hz); ev = v x h / mu - r / |r|; e = |ev|.

Steps: check the inputs; form h and reject h = 0; form p and the eccentricity vector; take i with the atan2 form; take the node direction xhat = [-hy, hx, 0] / hypot(hx, hy) and raan = atan2(hx, -hy) (raan = 0 and xhat = the x axis for an equatorial orbit); form yhat = (h / |h|) x xhat; take argp = atan2(ev . yhat, ev . xhat) (0 for a circular orbit) and the angle u = atan2(r . yhat, r . xhat); nu = u - argp. raan and argp are put in [0, 2 pi) and nu in (-pi, pi].

Valid range: r, v finite; mu > 0. Errors: `InvalidInput` (named field r, v or mu); `NoValue` for h = 0.

Derivation. The starting equations are the constants of two-body motion derived for `classical_to_state`: h = r x v, p = h^2/mu, ev = v x h/mu - r/|r| with |ev| = e, and the orbit-plane relations r = p/(1 + e cos nu). The normal h/|h| = (sin i sin raan, -sin i cos raan, cos i) from the rotation Rz(raan) Rx(i). So i = atan2(hypot(hx, hy), hz), which is exact near 0 and pi; the node direction z x h = (-hy, hx, 0) has the angle raan from the x axis with cos raan = -hy/hypot and sin raan = hx/hypot, so raan = atan2(hx, -hy). With xhat the unit node vector and yhat = (h/|h|) x xhat, the perigee direction ev/e has the components (cos argp, sin argp) in (xhat, yhat), so argp = atan2(ev.yhat, ev.xhat); the position has the angle u = atan2(r.yhat, r.xhat) = argp + nu, so nu = u - argp. Conventions of the code: an equatorial orbit (hypot(hx, hy) = 0) has no node, and the code takes xhat as the x axis and raan = 0; a circular orbit has no perigee, and the code takes argp = 0 so nu = u. The angles are reduced to [0, 2 pi) (raan, argp) and (-pi, pi] (nu).

## classical_to_delaunay

Calculates the Delaunay variables of an ellipse from the classical elements.

Equation: G = sqrt(mu p); L = G / sqrt(1 - e^2) = sqrt(mu a); H = G cos i; l = M (the mean anomaly of nu); g = argp; h = raan.

Steps: check the inputs; form G and L; take the eccentric anomaly from nu and the mean anomaly from it; copy argp and raan.

Valid range: p, mu > 0; e in [0, 1); i in [0, pi]; angles finite. Errors: `InvalidInput`; `NoValue`.

Derivation. The Delaunay set is defined by L = sqrt(mu a), G = sqrt(mu a (1 - e^2)), H = G cos i, l = M, g = argp, h = raan. Since p = a (1 - e^2), G = sqrt(mu p) and L = G/sqrt(1 - e^2), which is the form of the code. The mean anomaly M comes from nu by the eccentric anomaly: E from `eccentric_from_true` and M = E - e sin E (Kepler's equation, the area rule derived for `eccentric_from_mean`). g and h are copied. Each of L, G, H is the action of one angle, and the code uses the definition only; no further property is needed.

## delaunay_to_classical

Calculates the classical elements from the Delaunay variables.

Equation: e = sqrt((L - G)/L) sqrt(1 + G/L); p = (G / sqrt(mu))^2; cos i = H / G with sin i = sqrt((G - |H|)/G) sqrt(1 + |cos i|); raan = h; argp = g; nu from the mean anomaly l and e.

Steps: check 0 < G <= L and |H| <= G; form e (reject e >= 1 after rounding); form p; form i with atan2(sin i, cos i); solve Kepler's equation for nu with `true_from_mean`.

Valid range: L > 0; G in (0, L]; H in [-G, G]; mu > 0. Errors: `InvalidInput` (named field); `NoValue` when e rounds to 1 or p underflows.

Derivation. Start from the definition L = sqrt(mu a), G = sqrt(mu a (1 - e^2)), H = G cos i, l = M. Then (G/L)^2 = 1 - e^2, so e^2 = 1 - (G/L)^2 = ((L - G)/L)(1 + G/L), the product form of the code, which has no cancellation for G near L. The semi-latus rectum is p = a (1 - e^2) = G^2/mu = (G/sqrt(mu))^2. cos i = H/G and sin^2 i = 1 - (H/G)^2 = ((G - |H|)/G)(1 + |cos i|), so sin i = sqrt((G - |H|)/G) sqrt(1 + |cos i|) >= 0 and i = atan2(sin i, cos i) in [0, pi]. raan = h and argp = g. The true anomaly nu comes from M = l by `true_from_mean` with the e just found. The input must satisfy 0 < G <= L and |H| <= G, otherwise e^2 or sin^2 i would be negative.

## flight_path_angle

Calculates the flight path angle gamma (the angle of the velocity above the local horizontal) at true anomaly nu.

Equation: gamma = atan2(e sin nu, 1 + e cos nu).

Steps: check the inputs; form d = 1 + e cos nu and the radial part e sin nu; return atan2(radial, d).

Valid range: e >= 0; nu finite. Errors: `InvalidInput`; `NoValue` where d <= 0 (beyond the asymptote of a hyperbola).

Derivation. Start from the two velocity components of a conic, taken as the starting equations: radial v_r = sqrt(mu/p) e sin nu and transverse v_t = sqrt(mu/p) (1 + e cos nu). The flight path angle is the angle of the velocity above the local horizontal, so tan gamma = v_r / v_t. The common factor sqrt(mu/p) cancels and gives tan gamma = e sin nu / (1 + e cos nu). Taking atan2 with the positive denominator d keeps the angle in (-pi/2, pi/2).

## radius_at_true

Calculates the distance r from the focus at true anomaly nu.

Equation: r = p / (1 + e cos nu).

Steps: check the inputs; form d = 1 + e cos nu; reject d <= 0; return p / d.

Valid range: p > 0; e >= 0; nu finite. Errors: `InvalidInput`; `NoValue` where d <= 0.

Definition. The polar equation of a conic with the focus at the origin and the true anomaly nu measured from periapsis is r = p / (1 + e cos nu), where p is the semi-latus rectum and e the eccentricity. This function evaluates that definition.

## speed_at_true

Calculates the speed v at true anomaly nu.

Equation: v = sqrt(mu/p) sqrt((1 + e cos nu)^2 + (e sin nu)^2).

Steps: check the inputs; form d = 1 + e cos nu and the radial part e sin nu; return sqrt(mu/p) times hypot(d, radial).

Valid range: p, mu > 0; e >= 0; nu finite. Errors: `InvalidInput`; `NoValue` where d <= 0 or the result overflows.

Derivation. Start from the radial and transverse velocity of a conic, taken as starting equations: v_r = sqrt(mu/p) e sin nu and v_t = sqrt(mu/p) (1 + e cos nu). The speed is v = sqrt(v_r^2 + v_t^2), which is sqrt(mu/p) times hypot(1 + e cos nu, e sin nu). Expanding the squares gives v^2 = (mu/p)(1 + 2 e cos nu + e^2), the vis-viva value, so the form is the same as v^2 = mu (2/r - 1/a).

## true_at_radius

Calculates the true anomaly in [0, pi] at which the conic reaches the distance r.

Equation: cos nu = (p / r - 1) / e; nu = acos(cos nu).

Steps: check the inputs; reject e = 0; form the cosine; reject |cos nu| > 1; return the arc cosine. The other solution is -nu.

Valid range: p, r > 0; e > 0. Errors: `InvalidInput`; `NoValue` for a circle or a radius the conic does not reach.

Derivation. Start from the conic equation r = p / (1 + e cos nu), which is `radius_at_true`. Solve for the cosine: 1 + e cos nu = p/r, so cos nu = (p/r - 1)/e (for e > 0; a circle has the same r at each nu). A radius that the conic does not reach gives |cos nu| > 1 and no value. The arc cosine returns nu in [0, pi]; because cos is even, -nu is the second solution.
