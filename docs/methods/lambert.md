# Methods of src/lambert.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## lambert

Calculates the velocities v1 and v2 at both ends of the transfer of time tof between r1 and r2 that does not complete a revolution.

Equation: A = tm sqrt(2 n1 n2) cos(theta/2) with n1 = |r1|, n2 = |r2|, theta the angle between r1 and r2, and tm = +1 or -1 by the direction and the sign of (r1 x r2)_z; y = n1 + n2 + A (psi c3 - 1) / sqrt(c2); chi = sqrt(y / c2); t = (chi^3 c3 + A sqrt(y)) / sqrt(mu); f = 1 - y / n1, g = A sqrt(y / mu), gdot = 1 - y / n2; v1 = (r2 - f r1) / g, v2 = (gdot r2 - r1) / g. Here c2 and c3 are the Stumpff functions of psi.

Steps: check the inputs; build the geometry (angle, A); pick the coordinate of the time equation (psi, or for a short transfer a coordinate y0 that gives psi = -16 asinh^2(sqrt(y0 - coordinate) / (2 sqrt(2 A)))); bracket the root of t - tof, doubling the lower end until the residual is not positive; narrow the bracket with the Illinois method of false position, taking the midpoint when the interpolated point is not well inside the bracket (at most 300 steps); stop when the bracket is at most 2 eps wide; form f, g, gdot and the two velocities (for near antipodal endpoints, A cos(theta/2) small, in a radial and transverse basis).

Valid range: r1 and r2 finite and not zero; tof, mu > 0. Errors: `InvalidInput` (named field); `NoValue` for collinear positions.

Source: the universal-variable method for the Lambert problem. No source was read; Vallado 2013 is named with locator missing.

## lambert_multi

Calculates the Lambert velocities for a transfer with a given number of whole revolutions on the left or the right branch.

Steps: check the inputs; the root lies in the psi interval (4 pi^2 N^2, 4 pi^2 (N + 1)^2); find the minimum time of that interval by bisection on the sign of the slope (300 steps at most); if the time there is above the requested time, return `NoValue`; solve the left or right branch between the minimum and the singular end by bisection on the time residual (300 steps at most, `NoConvergence` after that); form the velocities as in `lambert`.

Valid range: as `lambert`; revs up to the range of the code (an interval that cannot be represented gives `NoValue`). Errors: `InvalidInput`; `NoValue`; `NoConvergence`.

Source: the universal-variable method with revolutions. No source was read; Vallado 2013 is named with locator missing.

## lambert_min_energy

Calculates the semi-major axis and the time of flight of the minimum-energy transfer.

Equation: a_min = s / 2; t = a sqrt(a / mu) (delta + sin delta) for the short way and a sqrt(a / mu) (2 pi - delta - sin delta) for the long way, with delta = 2 atan2(sqrt(chord), sqrt(s - chord)), s the semi-perimeter (n1 + n2 + chord) / 2.

Steps: check the inputs; form the geometry; form delta with the atan2 form; evaluate the time.

Valid range: positions finite and not zero; mu > 0. Errors: `InvalidInput`; `NoValue`.

Derivation. Let the triangle have the sides r1, r2 and the chord c, with s = (r1 + r2 + c)/2. For a point on an ellipse the distances to the two foci add to 2 a. The empty focus lies on the circles of the radii 2 a - r1 and 2 a - r2 about the two points; the circles meet only if their radii add to at least c, that is 4 a - r1 - r2 >= c, so a >= (r1 + r2 + c)/4 = s/2, and a_min = s/2. Lagrange's time equation is sqrt(mu) t = a^(3/2) ((A - sin A) - (B - sin B)) with sin^2(A/2) = s/(2 a) and sin^2(B/2) = (s - c)/(2 a) (the sign of B is reversed for the long way). At a = s/2, sin^2(A/2) = 1 so A = pi, and sin^2(B/2) = (s - c)/s. The code takes delta = 2 atan2(sqrt(c), sqrt(s - c)), for which sin^2(delta/2) = c/s, so delta = pi - B. For the short way sqrt(mu) t = a^(3/2) (pi - (B - sin B)) = a^(3/2)(delta + sin delta), since B - sin B = pi - delta - sin delta. For the long way the sign of B is reversed: a^(3/2)(pi + B - sin B) = a^(3/2)(2 pi - delta - sin delta). Divide by sqrt(mu): t = a sqrt(a/mu) (...), the equation of the code.

## lambert_parabolic_time

Calculates the time of the parabolic transfer, the limit between ellipses and hyperbolas.

Equation: t = sqrt(2) (s^(3/2) -/+ (s - chord)^(3/2)) / (3 sqrt(mu)); the sign is - for the short way and + for the long way. For the short way the difference of cubes is factored as chord (s + sqrt(s d) + d) / (sqrt(s) + sqrt(d)) with d = s - chord, so that no digits cancel.

Steps: check the inputs; form the geometry; evaluate the formula.

Valid range: positions finite and not zero; mu > 0. Errors: `InvalidInput`; `NoValue`.

Derivation. Start from Lagrange's time equation sqrt(mu) t = a^(3/2) ((A - sin A) - (B - sin B)) with sin^2(A/2) = s/(2 a) and sin^2(B/2) = (s - c)/(2 a) (the sign of B is reversed for the long way), see `lambert_min_energy`. Let a go to infinity: A and B go to 0, and with x - sin x = x^3/6 + O(x^5) and A = 2 sqrt(s/(2 a)) + ..., B = 2 sqrt((s - c)/(2 a)) + ..., a^(3/2) (A^3 - B^3)/6 = a^(3/2) (8/6) ((s/(2a))^(3/2) - ((s - c)/(2a))^(3/2)) = (sqrt(2)/3)(s^(3/2) - (s - c)^(3/2)). So t = (sqrt(2)/(3 sqrt(mu))) (s^(3/2) -/+ (s - c)^(3/2)), with the minus sign for the short way and the plus sign for the long way (B changes sign). For the short way, with d = s - c, s^(3/2) - d^(3/2) = (s^3 - d^3)/(s^(3/2) + d^(3/2)); the code uses s - d = c and s^3 - d^3 = c (s^2 + s d + d^2), written as c (s + sqrt(s d) + d)/(sqrt(s) + sqrt(d)), which is the same number (s^(3/2) - d^(3/2) = (sqrt(s) - sqrt(d))(s + sqrt(s d) + d) and sqrt(s) - sqrt(d) = c/(sqrt(s) + sqrt(d))) and has no cancellation.
