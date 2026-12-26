# Methods of src/kepler.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## eccentric_from_mean

Solves Kepler's equation E - e sin E = M for the eccentric anomaly E of an ellipse.

Steps: check the inputs; return M when e = 0; split M into whole turns and a remainder m in [-pi, pi]; return the turns alone for m = 0 and E = pi for |m| = pi; otherwise solve for |m|. The bracket is [|m|, min(|m| + e, pi)], narrowed by the first guess (6 |m|)^(1/3). The solver is a bracketed Newton method: x starts at the upper end; each step takes the Newton point x - f/f' (f' = (1 - e) + 2 e sin^2(x/2)); if the point is outside the bracket it takes the midpoint; the bracket shrinks by the sign of f; the loop stops when f = 0 or when the step is at most 2 eps times the new value; after MAX_STEPS it returns `NoConvergence`. The sign of m and the turns are put back.

Valid range: e in [0, 1); M finite (M up to 1e5 and e up to 1 - 2^-52 in the fixtures). Errors: `InvalidInput`; `NoConvergence`; `NoValue`.

Source: Kepler's equation. No source was read; Vallado 2013 is named with locator missing.

## hyperbolic_from_mean

Solves e sinh H - H = M for the hyperbolic anomaly H.

Steps: check the inputs; return M for M = 0; work with |M|; the bracket is [asinh(|M|/e), min(|M|/(e - 1), (6 |M| / e)^(1/3))], cut to asinh(2 |M| / e) when the residual there is not negative; solve with the same bracketed Newton method as `eccentric_from_mean` with f' = (e - 1) + 2 e sinh^2(x/2); return the root with the sign of M.

Valid range: e > 1; M finite (up to 1e300 in the fixtures). Errors: `InvalidInput`; `NoConvergence`; `NoValue`.

Source: the hyperbolic Kepler equation. No source was read; Vallado 2013 is named with locator missing.

## true_from_parabolic_mean

Calculates the true anomaly of a parabola from its mean anomaly.

Equation: D = tan(nu/2) = 2 sinh(asinh(3M/2) / 3); nu = 2 atan D.

Steps: check that M is finite; form D with the hyperbolic sine form; return 2 atan D.

Valid range: M finite. Errors: `InvalidInput`; `NoValue` for a nonfinite result.

Derivation. Start from the conic equation r = p / (1 + cos nu) of the parabola, the angular momentum h = r^2 dnu/dt = sqrt(mu p), and the mean anomaly of a parabola defined as M = n (t - t0) with n = 2 sqrt(mu / p^3). With 1 + cos nu = 2 cos^2(nu/2), r = (p/2) sec^2(nu/2), so dt = r^2 dnu / h = (p^2 / (4 sqrt(mu p))) sec^4(nu/2) dnu. Put u = tan(nu/2): dnu = 2 du / (1 + u^2) and sec^4(nu/2) = (1 + u^2)^2, so dt = (p^2 / (2 sqrt(mu p))) (1 + u^2) du. Integrating from u = 0 gives t - t0 = (p^(3/2) / (2 sqrt(mu))) (u + u^3/3), hence M = u + u^3/3 (Barker's equation). To solve it for u, put u = 2 sinh s: u + u^3/3 = 2 sinh s + 8 sinh^3 s / 3 = (2/3)(3 sinh s + 4 sinh^3 s) = (2/3) sinh 3s. Setting this equal to M gives sinh 3s = 3M/2, so s = asinh(3M/2) / 3 and u = 2 sinh(asinh(3M/2) / 3). Then nu = 2 atan u.

## parabolic_mean_from_true

Calculates the mean anomaly of a parabola from the true anomaly.

Equation: D = tan(|nu|/2); M = D (1 + D^2/3) with the sign of nu.

Steps: check that nu is finite; reject |nu| > pi and a D that is not finite or is negative; return D (1 + D^2/3) with the sign of nu.

Valid range: |nu| < pi. Errors: `InvalidInput`; `NoValue` for |nu| >= pi.

Derivation. Barker's equation M = D + D^3/3 with D = tan(nu/2) follows from the conic equation of the parabola and the angular momentum; the steps are written in the section `true_from_parabolic_mean`. Factoring D gives M = D (1 + D^2/3), the form the code evaluates.

## true_from_mean

Calculates the true anomaly from the mean anomaly for any conic.

Steps: check that M is finite and e >= 0. For e < 1 solve with `eccentric_from_mean` and map with `true_from_eccentric`. For e = 1 use `true_from_parabolic_mean`. For e > 1 solve with `hyperbolic_from_mean` and map with `true_from_hyperbolic`.

Valid range: M finite; e >= 0. Errors: `InvalidInput` for e; the errors of the called function.

Source: the composition of the solutions of Kepler's equation. No source was read; Vallado 2013 is named with locator missing.

## time_of_flight

Calculates the time to go from true anomaly nu1 to nu2 on a conic.

Equation: t = (M2 - M1) / n with n = sqrt(mu (1 - e^2)^3 / p^3) (ellipse), n = 2 sqrt(mu / p^3) (parabola) and n = sqrt(mu (e^2 - 1)^3 / p^3) (hyperbola).

Steps: check the inputs; take each mean anomaly through the eccentric or hyperbolic anomaly (Barker's equation for e = 1); for 1 - |e| within 1/64 and a small series argument, replace the difference by the series sum of the near-parabolic form (1 + k) u^k terms until the sum stops changing; for an ellipse return t modulo the period in [0, period); otherwise return t.

Valid range: p, mu > 0; e >= 0; angles finite. Errors: `InvalidInput`; `NoValue`.

Source: Kepler's equation and the mean motion. No source was read; Vallado 2013 is named with locator missing.

## true_at_time

Calculates the true anomaly after a time dt from the true anomaly nu0.

Equation: M = M0 + n dt; nu = true_from_mean(M, e).

Steps: check the inputs; take M0 and n from nu0 (as in `time_of_flight`); add n dt; solve with `true_from_mean`; put the result in (-pi, pi].

Valid range: p, mu > 0; e >= 0; nu0 and dt finite. Errors: `InvalidInput`; `NoValue`; `NoConvergence`.

Source: Kepler's equation and the mean motion. No source was read; Vallado 2013 is named with locator missing.
