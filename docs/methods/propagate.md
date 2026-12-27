# Methods of src/propagate.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## universal_anomaly

Solves the universal Kepler equation for the universal anomaly chi after the time dt.

Equation: (rv0 / sqrt(mu)) chi^2 c2(psi) + (1 - alpha r0) chi^3 c3(psi) + r0 chi = sqrt(mu) dt, with psi = alpha chi^2 and c2, c3 the Stumpff functions.

Steps: check the inputs; return 0 for dt = 0; form the scaled target sqrt(mu) dt; open a bracket: start from hi = target / r0, halve it while the residual cannot be evaluated, then double hi until the residual changes sign against -dt; run a safeguarded Newton method on the bracket: take the Newton point, or the midpoint when it is outside the bracket or when the last step kept most of the bracket; update the bracket by the sign of the residual; stop when the residual is 0, the step is at most 2 eps of the value, or the iterate cycles at rounding; give up with `NoConvergence` after NEWTON_STEPS steps.

Valid range: r0, mu > 0; rv0, alpha, dt finite. Errors: `InvalidInput`; `NoValue` (scale or bracket not finite); `NoConvergence`.

Derivation. Regularise the time with ds/dt = sqrt(mu)/r. Two-body motion r'' = -mu r/|r|^3 gives, for the radius in the variable s with chi = s, the equation d^2 r/ds^2 = 1 - alpha r with alpha = 2/r0 - v0^2/mu = 1/a (the energy equation). Proof: with ' = d/ds and dt/ds = r/sqrt(mu), r' = (dr/dt) r/sqrt(mu) = (r.v)/sqrt(mu); d(r.v)/dt = v^2 + r.r'' = v^2 - mu/r, so r'' = (v^2 - mu/r) r/mu = (r v^2 - mu)/mu = 1 - alpha r, because v^2 = mu (2/r - alpha). Its solution with the Stumpff functions c_k(psi) = sum_j (-psi)^j/(2 j + k)!, psi = alpha chi^2, is r = r0 c0 + (rv0/sqrt(mu)) chi c1 + chi^2 c2 with rv0 = r0.v0. Since dt = r ds/sqrt(mu), integrate: sqrt(mu) dt = r0 chi c1 + (rv0/sqrt(mu)) chi^2 c2 + chi^3 c3 (using the relations d(chi^k c_k)/dchi = chi^(k-1) c_(k-1) and c0 = 1 - psi c2). Replace c1 = 1 - psi c3: r0 chi c1 = r0 chi - alpha r0 chi^3 c3, so the equation is (rv0/sqrt(mu)) chi^2 c2 + (1 - alpha r0) chi^3 c3 + r0 chi = sqrt(mu) dt, the equation of the code. The left side F(chi) has the derivative sqrt(mu) r(chi) > 0, so F is increasing and the root is unique. The code brackets the root, then takes safeguarded Newton steps (a midpoint step when the Newton point leaves the bracket).

## propagate

Calculates the state after the time dt on a Kepler orbit for every conic.

Equation: alpha = 2 / r0 - v^2 / mu; chi from `universal_anomaly`; psi = alpha chi^2; f = 1 - chi^2 c2 / r0; g = chi (r0 (1 - psi c3) + (rv0 / sqrt(mu)) chi c2) / sqrt(mu); r = f r0 + g v0; fdot = sqrt(mu) chi (psi c3 - 1) / (r0 |r|); gdot = 1 - chi^2 c2 / |r|; v = fdot r0 + gdot v0.

Steps: check the state parts and r0 not zero; return the input state for dt = 0; form alpha and rv0; solve for chi; form the Stumpff pair, f, g, the new position, and its length (reject a length that is not positive and finite); form fdot, gdot and the new velocity.

Valid range: r, v finite, r not zero; dt finite; mu > 0. Errors: `InvalidInput` (r, v, dt, mu); `NoValue` for an overflow; `NoConvergence`.

Derivation. The motion stays in the plane of r0 and v0 (h is constant), so r = f r0 + g v0 and v = fdot r0 + gdot v0 with scalar functions of time. Take the dot and cross products with r0 and v0 and the solution of `universal_anomaly`: r = r0 c0 + (rv0/sqrt(mu)) chi c1 + chi^2 c2 as vector coefficients: the part along r0 is f = 1 - chi^2 c2/r0, and the part along v0 is g = dt - chi^3 c3/sqrt(mu); using the time equation of `universal_anomaly` to put dt in g gives g = chi (r0 (1 - psi c3) + (rv0/sqrt(mu)) chi c2)/sqrt(mu), the form of the code. Differentiate in time with d chi/dt = sqrt(mu)/|r|: fdot = sqrt(mu) chi (psi c3 - 1)/(r0 |r|) and gdot = 1 - chi^2 c2/|r|. The constancy of h = r x v gives f gdot - g fdot = 1, which is a check of these four. The code forms |r| from the new position and rejects a length that is not positive and finite.

## propagate_j2_secular

Calculates the classical elements after the time dt when the node, the periapsis and the mean anomaly drift at the first-order J2 rates.

Equation: a = p / (1 - e^2); the rates come from `j2_rates`; raan' = raan + raan_dot dt; argp' = argp + argp_dot dt; M' = M + mean_anomaly_dot dt, with M from nu; nu' = true_from_mean(M', e). p, e and i stay the same.

Steps: check the inputs; form a and the rates; form M from nu; advance the three angles; put raan and argp in [0, 2 pi) and nu in (-pi, pi].

Valid range: p, mu, r_eq > 0; e in [0, 1); i in [0, pi]; angles, dt and j2 finite. Errors: `InvalidInput`; `NoValue`; `NoConvergence`.

Derivation. The secular rates of the elements under J2 are derived for `j2_rates`: they are constant at first order. With p, e and i unchanged, the three angles move linearly: raan' = raan + raan_dot dt, argp' = argp + argp_dot dt and M' = M + mean_anomaly_dot dt, where M is the mean anomaly of nu (from `eccentric_from_true` and Kepler's equation) and a = p/(1 - e^2). The new true anomaly is nu' = true_from_mean(M', e). The angles raan and argp are put in [0, 2 pi) and nu in (-pi, pi].
