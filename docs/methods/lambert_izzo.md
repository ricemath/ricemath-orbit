# Methods of src/lambert_izzo.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## lambert_izzo

Calculates the velocities at both ends of the transfer of time tof between r1 and r2 without a full revolution, with the lambda-x time equation.

Equation: s = (n1 + n2 + chord) / 2; lambda = sqrt(1 - chord / s), negative when the direction asks for the long way (sign of (r1 x r2)_z against the direction); T = sqrt(2 mu / s^3) tof; the nondimensional time T(x) is the Lagrange time equation in x: for x < 1, T = (alpha - sin alpha - beta + sin beta) / (2 (1 - x^2)^(3/2)) with alpha = 2 acos x and beta = 2 sign(lambda) asin(sqrt(lambda^2 (1 - x^2))); for x > 1 the hyperbolic form with sinh and asinh; at x = 1, T = (2/3)(1 - lambda^3).

Steps: check the inputs; form the geometry and reject collinear positions; solve T(x) = T for x. With no revolution: start with the upper bound 2 and double it until T(hi) < T, then bisect on [-1, hi] (at most 4000 steps, stop when the midpoint no longer lies inside the bracket). Then form the radial and transverse velocities from x and lambda.

Valid range: r1, r2 finite and not zero; tof, mu finite and > 0. Errors: `InvalidInput` (named field); `NoValue` for collinear positions.

Source: the lambda-x formulation of Izzo, Celestial Mechanics and Dynamical Astronomy 121(1), 1-15. The register entry was checked in Crossref on 2026-12-25 (publication data only); the paper was not read, so the locator is missing and the function stays in the gap list. The Crossref year is 2014; the spec writes 2015.

## lambert_izzo_multi

Calculates the Izzo Lambert velocities for a transfer with `revs` whole revolutions on the left or the right branch.

Steps: reject revs above 65535 (`InvalidInput` for `revs`); check the inputs and form the geometry and T as in `lambert_izzo`; for revs > 0 find the minimum of T(x) on (-1, 1) by a golden-section search (at most 400 steps); if T at the minimum is above the requested T return `NoValue` ("time below multi-revolution minimum"); bisect on [x_min, 1] for the right branch or on [-1, x_min] for the left branch; form the velocities as in `lambert_izzo`. T(x) adds 2 pi revs to the angle term.

Valid range: as `lambert_izzo`; revs <= 65535. Errors: `InvalidInput`; `NoValue`.

Source: the multi-revolution form of the lambda-x method of Izzo. The paper was not read; the locator is missing.
