# Methods of src/propagate.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## universal_anomaly

Solves the universal Kepler equation for the universal anomaly chi after the time dt.

Equation: (rv0 / sqrt(mu)) chi^2 c2(psi) + (1 - alpha r0) chi^3 c3(psi) + r0 chi = sqrt(mu) dt, with psi = alpha chi^2 and c2, c3 the Stumpff functions.

Steps: check the inputs; return 0 for dt = 0; form the scaled target sqrt(mu) dt; open a bracket: start from hi = target / r0, halve it while the residual cannot be evaluated, then double hi until the residual changes sign against -dt; run a safeguarded Newton method on the bracket: take the Newton point, or the midpoint when it is outside the bracket or when the last step kept most of the bracket; update the bracket by the sign of the residual; stop when the residual is 0, the step is at most 2 eps of the value, or the iterate cycles at rounding; give up with `NoConvergence` after NEWTON_STEPS steps.

Valid range: r0, mu > 0; rv0, alpha, dt finite. Errors: `InvalidInput`; `NoValue` (scale or bracket not finite); `NoConvergence`.

Source: the universal-variable formulation. No source was read; Vallado 2013 is named with locator missing.

## propagate

Calculates the state after the time dt on a Kepler orbit for every conic.

Equation: alpha = 2 / r0 - v^2 / mu; chi from `universal_anomaly`; psi = alpha chi^2; f = 1 - chi^2 c2 / r0; g = chi (r0 (1 - psi c3) + (rv0 / sqrt(mu)) chi c2) / sqrt(mu); r = f r0 + g v0; fdot = sqrt(mu) chi (psi c3 - 1) / (r0 |r|); gdot = 1 - chi^2 c2 / |r|; v = fdot r0 + gdot v0.

Steps: check the state parts and r0 not zero; return the input state for dt = 0; form alpha and rv0; solve for chi; form the Stumpff pair, f, g, the new position, and its length (reject a length that is not positive and finite); form fdot, gdot and the new velocity.

Valid range: r, v finite, r not zero; dt finite; mu > 0. Errors: `InvalidInput` (r, v, dt, mu); `NoValue` for an overflow; `NoConvergence`.

Source: the f and g functions of the universal-variable method. No source was read; Vallado 2013 is named with locator missing.

## propagate_j2_secular

Calculates the classical elements after the time dt when the node, the periapsis and the mean anomaly drift at the first-order J2 rates.

Equation: a = p / (1 - e^2); the rates come from `j2_rates`; raan' = raan + raan_dot dt; argp' = argp + argp_dot dt; M' = M + mean_anomaly_dot dt, with M from nu; nu' = true_from_mean(M', e). p, e and i stay the same.

Steps: check the inputs; form a and the rates; form M from nu; advance the three angles; put raan and argp in [0, 2 pi) and nu in (-pi, pi].

Valid range: p, mu, r_eq > 0; e in [0, 1); i in [0, pi]; angles, dt and j2 finite. Errors: `InvalidInput`; `NoValue`; `NoConvergence`.

Source: the first-order secular theory of the J2 perturbation. No source was read; Vallado 2013 is named with locator missing.
