# Methods of src/anomaly.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## true_from_eccentric

Calculates the true anomaly nu of an ellipse from the eccentric anomaly E (radians).

Equation: beta = e / (1 + sqrt(1 - e^2)); nu = E + 2 atan2(beta sin E, (1 - beta) + 2 beta sin^2(E/2)).

Steps: check the inputs; take beta and 1 - beta from one helper; form the denominator (1 - beta) + 2 beta sin^2(E/2) with the half angle sine; add 2 atan2 of beta sin E over that denominator to E. The atan2 form keeps the turns of E, so no branch is chosen.

Valid range: `e` in [0, 1); the angle is any finite angle in radians and its turns are kept. Errors: `InvalidInput` for a nonfinite angle (named) or for `e` outside the range (named `e`); `NoValue` for a nonfinite result.

Source: the relation is the half-angle form of cos nu = (cos E - e) / (1 - e cos E). No source was read; Vallado 2013 is named with locator missing.

## eccentric_from_true

Calculates the eccentric anomaly E of an ellipse from the true anomaly nu (radians).

Equation: beta = e / (1 + sqrt(1 - e^2)); E = nu - 2 atan2(beta sin nu, (1 - beta) + 2 beta cos^2(nu/2)).

Steps: check the inputs; form beta; form the denominator with the half angle cosine; subtract 2 atan2(beta sin nu, denominator) from nu. The turns of nu are kept.

Valid range: `e` in [0, 1); the angle is any finite angle in radians and its turns are kept. Errors: `InvalidInput` for a nonfinite angle (named) or for `e` outside the range (named `e`); `NoValue` for a nonfinite result.

Source: the inverse of the map of `true_from_eccentric`. No source was read; Vallado 2013 is named with locator missing.

## mean_from_eccentric

Calculates the mean anomaly M of an ellipse from the eccentric anomaly E (radians).

Equation: M = E - e sin E.

Steps: check the inputs. For |E| > 1 return E - e sin E. For |E| <= 1 return (1 - e) E + e (E - sin E), where E - sin E is summed from the series E^3/6 - E^5/120 + ... (terms up to k = 10) so that no digits cancel near E = 0. Both forms are the same number in exact arithmetic.

Valid range: `e` in [0, 1); E finite. Errors: `InvalidInput` (named field); `NoValue` for a nonfinite result.

Definition. Kepler's equation defines the mean anomaly of an ellipse as M = E - e sin E, where E is the eccentric anomaly of the point. The series form follows by writing E - e sin E = (1 - e) E + e (E - sin E) and expanding sin E in its Taylor series. This function applies that definition.

## true_from_hyperbolic

Calculates the true anomaly nu of a hyperbola from the hyperbolic anomaly H.

Equation: nu = 2 atan2(sqrt(e + 1) tanh(H/2), sqrt(e - 1)).

Steps: check the inputs; take the half angle hyperbolic tangent; return twice the atan2 of sqrt(e + 1) tanh(H/2) over sqrt(e - 1). The result lies between the asymptote angles.

Valid range: e > 1; H finite. Errors: `InvalidInput` for a nonfinite H or `e` not above 1; `NoValue` for a nonfinite result.

Source: the half-angle relation of the hyperbola. No source was read; Vallado 2013 is named with locator missing.

## hyperbolic_from_true

Calculates the hyperbolic anomaly H from the true anomaly nu (radians).

Equation: H = 2 atanh(sqrt(e - 1) tan(nu/2) / sqrt(e + 1)).

Steps: check the inputs; form the argument of atanh; return twice atanh of it.

Valid range: e > 1; nu finite and strictly between the asymptotes (cos nu > -1/e). Errors: `InvalidInput`; `NoValue` at or beyond an asymptote and for an overflow.

Source: the inverse of `true_from_hyperbolic`. No source was read; Vallado 2013 is named with locator missing.

## mean_from_hyperbolic

Calculates the mean anomaly M of a hyperbola from the hyperbolic anomaly H.

Equation: M = e sinh H - H.

Steps: check the inputs. For |H| > 1 return e sinh H - H. For |H| <= 1 return (e - 1) H + e (sinh H - H), with sinh H - H summed from the series H^3/6 + H^5/120 + ... so that no digits cancel near H = 0.

Valid range: e > 1; H finite. Errors: `InvalidInput`; `NoValue` for an overflow.

Definition. The mean anomaly of a hyperbola is defined by M = e sinh H - H, the hyperbolic counterpart of Kepler's equation. The series form follows from e sinh H - H = (e - 1) H + e (sinh H - H) and the Taylor series of sinh. This function applies that definition.
