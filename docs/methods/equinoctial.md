# Methods of src/equinoctial.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## equinoctial_to_state

Calculates the position and velocity from the modified equinoctial elements (p, f, g, h, k, l).

Equation: s2 = 1 + h^2 + k^2; fhat = [1 - k^2 + h^2, 2hk, -2k] / s2; ghat = [2hk, 1 + k^2 - h^2, 2h] / s2; w = 1 + f cos l + g sin l; r = p / w (cos l fhat + sin l ghat); v = sqrt(mu/p) (-(g + sin l) fhat + (f + cos l) ghat).

Steps: check the inputs; reject w <= 0; form the two frame vectors; form the position and velocity from the equations.

Valid range: p, mu > 0; f, g, h, k, l finite. Errors: `InvalidInput` (named field); `NoValue` for w <= 0.

Source: the modified equinoctial set of Walker, Ireland and Owens (1985) and the two-body relations. No source was read; the locators are missing.

## state_to_equinoctial

Calculates the modified equinoctial elements from a position and a velocity.

Equation: hv = r x v; p = |hv|^2 / mu; c = |hv| + hz (or (hx^2 + hy^2) / (|hv| - hz) when hz < 0); h = -hy / c; k = hx / c; (fhat, ghat) from h and k as in `equinoctial_to_state`; ev = v x hv / mu - r / |r|; f = ev . fhat; g = ev . ghat; l = atan2(r . ghat, r . fhat).

Steps: check the inputs; form the angular momentum and reject hv = 0; reject c = 0 (inclination pi, where the set is singular); form the frame, the eccentricity vector and the elements; put l in [0, 2 pi); the result passes a finite check.

Valid range: r, v finite; mu > 0. Errors: `InvalidInput`; `NoValue` for w <= 0, h = 0 and i = pi.

Source: the same set and relations as `equinoctial_to_state`. No source was read; the locators are missing.

## classical_to_equinoctial

Calculates the modified equinoctial elements from the classical elements.

Equation: f = e cos(argp + raan); g = e sin(argp + raan); h = tan(i/2) cos raan; k = tan(i/2) sin raan; l = raan + argp + nu; p is unchanged.

Steps: check the inputs; form t = tan(i/2); form the five quantities; the result passes a finite check.

Valid range: p > 0; e >= 0; i in [0, pi]; angles finite. Errors: `InvalidInput`; `NoValue` when an element is not finite (i = pi).

Source: the definition of the set by Walker, Ireland and Owens (1985). The paper was not read; the locator is missing.

## equinoctial_to_classical

Calculates the classical elements from the modified equinoctial elements.

Equation: e = sqrt(f^2 + g^2); i = 2 atan(sqrt(h^2 + k^2)); raan = atan2(k, h); longitude of periapsis lp = atan2(g, f) (0 when e = 0); argp = lp - raan; nu = l - lp.

Steps: form e and t = hypot(h, k); form raan (0 when t = 0), lp, and the other elements; put raan and argp in [0, 2 pi) and nu in (-pi, pi]. The function checks no input; a nonfinite e gives `NoValue`.

Valid range: any finite element set. Errors: `NoValue` for a nonfinite e.

Source: the inverse of `classical_to_equinoctial`. The paper was not read; the locator is missing.

## mean_longitude_from_true

Calculates the mean longitude from the true longitude for the eccentricity vector (f, g).

Equation: e = hypot(f, g); s = sqrt(1 - e^2); F = L + 2 atan2(g cos L - f sin L, 1 + s + f cos L + g sin L); mean longitude = F - f sin F + g cos F.

Steps: check the inputs and e < 1; put L in [0, 2 pi); return L when e = 0; form the eccentric longitude F; form the mean longitude; put it in [0, 2 pi).

Valid range: f, g finite with e < 1. Errors: `InvalidInput`; `NoValue`.

Source: Kepler's equation in the equinoctial longitudes. No source was read; Vallado 2013 is named with locator missing.

## eccentric_longitude_from_mean

Calculates the eccentric longitude F from the mean longitude lambda for the eccentricity vector (f, g).

Equation: F - f sin F + g cos F = lambda.

Steps: check the inputs; put lambda in [0, 2 pi); return it when e = 0; start at F = lambda with the bracket [lambda - e, lambda + e]; take Newton steps with the derivative 1 - f cos F - g sin F; if a step leaves the bracket, take the midpoint; stop when the residual is 0 or the step is at most 2 eps |F|; give up with `NoConvergence` after 100 steps.

Valid range: f, g finite with e < 1. Errors: `InvalidInput`; `NoConvergence`.

Source: Kepler's equation in the equinoctial longitudes. No source was read; Vallado 2013 is named with locator missing.

## true_longitude_from_mean

Calculates the true longitude from the mean longitude for the eccentricity vector (f, g).

Equation: F from `eccentric_longitude_from_mean`; lp = atan2(g, f); L = true_from_eccentric(F - lp, e) + lp.

Steps: solve for F; return F when e = 0; shift by the longitude of periapsis lp; apply the ellipse map of `true_from_eccentric`; put the sum in [0, 2 pi).

Valid range: f, g finite with e < 1. Errors: `InvalidInput`; `NoConvergence`; `NoValue`.

Source: the relation between the longitudes and the anomalies. No source was read; Vallado 2013 is named with locator missing.
