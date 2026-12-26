# Methods of src/stumpff.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## stumpff_c2

Calculates the Stumpff function c2(psi) of the universal-variable formulation.

Equation: c2 = (1 - cos s) / psi with s = sqrt(psi) for psi > 0; c2 = (cosh s - 1) / (-psi) for psi < 0; c2 = 1/2 at 0. Equivalent form used: c2 = 2 (sin(s/2) / s)^2 (sinh for psi < 0).

Steps: for |psi| <= 1 sum the series sum over k of (-psi)^k / (2k + 2)! (terms to k = 12); otherwise form s = sqrt(|psi|), h = sin(s/2) / s (or sinh(s/2) / s for psi < 0) and return 2 h^2.

Valid range: psi finite (`InvalidInput` otherwise); `NoValue` when the result overflows (psi below about -5.24e5 for c2 in f64).

Definition. The Stumpff function c2 is defined by the series c2(psi) = sum_{k >= 0} (-psi)^k / (2k + 2)!, which equals (1 - cos sqrt(psi)) / psi for psi > 0, 1/2 at psi = 0 and (cosh sqrt(-psi) - 1) / (-psi) for psi < 0. The half angle form follows from 1 - cos s = 2 sin^2(s/2). This function applies that definition.

## stumpff_c3

Calculates the Stumpff function c3(psi) of the universal-variable formulation.

Equation: c3 = (s - sin s) / (psi s) with s = sqrt(psi) for psi > 0; c3 = (sinh s - s) / (-psi s) with s = sqrt(-psi) for psi < 0; c3 = 1/6 at 0.

Steps: for |psi| <= 1 sum the series sum over k of (-psi)^k / (2k + 3)! (terms to k = 12); for psi > 0 use the closed form; for psi < 0 use the sinh form, and where sinh s overflows use the exponential form c3 = exp(s - 3 ln s) / 2 with a corrected tail (the `c3_large` helper) so that the result stays finite.

Valid range: psi finite (`InvalidInput` otherwise); `NoValue` when the result overflows (psi below about -5.24e5 for c2 in f64).

Definition. The Stumpff function c3 is defined by the series c3(psi) = sum_{k >= 0} (-psi)^k / (2k + 3)!, which equals (s - sin s) / (psi s) for psi > 0, 1/6 at 0 and (sinh s - s) / (-psi s) for psi < 0. This function applies that definition.
