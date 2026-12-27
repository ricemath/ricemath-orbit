# Methods of src/anomaly.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## true_from_eccentric

Calculates the true anomaly nu of an ellipse from the eccentric anomaly E (radians).

Equation: beta = e / (1 + sqrt(1 - e^2)); nu = E + 2 atan2(beta sin E, (1 - beta) + 2 beta sin^2(E/2)).

Steps: check the inputs; take beta and 1 - beta from one helper; form the denominator (1 - beta) + 2 beta sin^2(E/2) with the half angle sine; add 2 atan2 of beta sin E over that denominator to E. The atan2 form keeps the turns of E, so no branch is chosen.

Valid range: `e` in [0, 1); the angle is any finite angle in radians and its turns are kept. Errors: `InvalidInput` for a nonfinite angle (named) or for `e` outside the range (named `e`); `NoValue` for a nonfinite result.

Derivation. Put the focus at the origin and the pericentre on the x axis. The ellipse is a circle of radius a compressed in y by sqrt(1 - e^2), so the starting equations are r cos nu = a (cos E - e) and r sin nu = a sqrt(1 - e^2) sin E, with r = a (1 - e cos E). Divide: tan(nu/2) = sin nu / (1 + cos nu). With 1 + cos nu = a (1 - e cos E + cos E - e)/r = a (1 - e)(1 + cos E)/r and sin nu = a sqrt(1 - e^2) sin E / r this gives tan(nu/2) = sqrt((1 + e)/(1 - e)) tan(E/2). Write q = sqrt((1 + e)/(1 - e)) = (1 + beta)/(1 - beta) with beta = e / (1 + sqrt(1 - e^2)) (check: (1 + beta)/(1 - beta) = (1 + sqrt(1 - e^2) + e)/(1 + sqrt(1 - e^2) - e), and the square of this equals (1 + e)/(1 - e) after the product with the conjugate). Then tan(nu/2) = ((1 + beta)/(1 - beta)) tan(E/2), and the subtraction rule tan(x - y) = (tan x - tan y)/(1 + tan x tan y) with x = nu/2 and y = E/2 gives tan((nu - E)/2) = (q - 1) t/(1 + q t^2) with t = tan(E/2). Insert q = (1 + beta)/(1 - beta): the numerator is 2 beta t/(1 - beta) and the denominator is ((1 - beta) + (1 + beta) t^2)/(1 - beta). Multiply by cos^2(E/2): tan((nu - E)/2) = beta sin E / ((1 - beta) cos^2(E/2) + (1 + beta) sin^2(E/2)) = beta sin E / (1 - beta cos E), and 1 - beta cos E = (1 - beta) + 2 beta sin^2(E/2). So nu = E + 2 atan2(beta sin E, (1 - beta) + 2 beta sin^2(E/2)), the equation of the code. The positive denominator keeps the turns of E.

## eccentric_from_true

Calculates the eccentric anomaly E of an ellipse from the true anomaly nu (radians).

Equation: beta = e / (1 + sqrt(1 - e^2)); E = nu - 2 atan2(beta sin nu, (1 - beta) + 2 beta cos^2(nu/2)).

Steps: check the inputs; form beta; form the denominator with the half angle cosine; subtract 2 atan2(beta sin nu, denominator) from nu. The turns of nu are kept.

Valid range: `e` in [0, 1); the angle is any finite angle in radians and its turns are kept. Errors: `InvalidInput` for a nonfinite angle (named) or for `e` outside the range (named `e`); `NoValue` for a nonfinite result.

Derivation. Start from tan((nu - E)/2) = beta sin E / (1 - beta cos E) with beta = e / (1 + sqrt(1 - e^2)), derived for `true_from_eccentric`. The same ratio can be written in nu: from tan(nu/2) = ((1 + beta)/(1 - beta)) tan(E/2) put t = tan(nu/2), so tan(E/2) = ((1 - beta)/(1 + beta)) t, and tan((nu - E)/2) = (t - u)/(1 + t u) with u = ((1 - beta)/(1 + beta)) t. The numerator is 2 beta t/(1 + beta); the denominator is ((1 + beta) + (1 - beta) t^2)/(1 + beta). Multiply by cos^2(nu/2): tan((nu - E)/2) = beta sin nu / ((1 + beta) cos^2(nu/2) + (1 - beta) sin^2(nu/2)) = beta sin nu / (1 + beta cos nu), and 1 + beta cos nu = (1 - beta) + 2 beta cos^2(nu/2). Hence E = nu - 2 atan2(beta sin nu, (1 - beta) + 2 beta cos^2(nu/2)), the equation of the code. The turns of nu are kept because the denominator is positive for 0 <= beta < 1.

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

Derivation. For the hyperbola (e > 1, a < 0) put E = i H in the ellipse relations (cos E = cosh H, sin E = i sinh H, a (1 - e cosh H) = r with a < 0). The starting equations are r cos nu = |a| (e - cosh H) and r sin nu = |a| sqrt(e^2 - 1) sinh H, with r = |a| (e cosh H - 1). As for the ellipse, tan(nu/2) = sin nu / (1 + cos nu) = sqrt(e^2 - 1) sinh H / (e cosh H - 1 + e - cosh H) = sqrt(e^2 - 1) sinh H / ((e - 1)(cosh H + 1)) = sqrt((e + 1)/(e - 1)) tanh(H/2), because sinh H/(1 + cosh H) = tanh(H/2). The code takes nu = 2 atan2(sqrt(e + 1) tanh(H/2), sqrt(e - 1)): the denominator sqrt(e - 1) is positive, so nu lies in (-pi, pi), between the asymptote angles because |tanh| < 1.

## hyperbolic_from_true

Calculates the hyperbolic anomaly H from the true anomaly nu (radians).

Equation: H = 2 atanh(sqrt(e - 1) tan(nu/2) / sqrt(e + 1)).

Steps: check the inputs; form the argument of atanh; return twice atanh of it.

Valid range: e > 1; nu finite and strictly between the asymptotes (cos nu > -1/e). Errors: `InvalidInput`; `NoValue` at or beyond an asymptote and for an overflow.

Derivation. Start from tan(nu/2) = sqrt((e + 1)/(e - 1)) tanh(H/2), derived for `true_from_hyperbolic`. Solve for the hyperbolic tangent: tanh(H/2) = sqrt((e - 1)/(e + 1)) tan(nu/2). Since H/2 = atanh(tanh(H/2)), the code returns H = 2 atanh(sqrt(e - 1) tan(nu/2) / sqrt(e + 1)). The argument has modulus below 1 exactly when |nu| is below the asymptote angle acos(-1/e), where cos nu > -1/e; beyond it the radius p/(1 + e cos nu) has no positive value and the function reports an error.

## mean_from_hyperbolic

Calculates the mean anomaly M of a hyperbola from the hyperbolic anomaly H.

Equation: M = e sinh H - H.

Steps: check the inputs. For |H| > 1 return e sinh H - H. For |H| <= 1 return (e - 1) H + e (sinh H - H), with sinh H - H summed from the series H^3/6 + H^5/120 + ... so that no digits cancel near H = 0.

Valid range: e > 1; H finite. Errors: `InvalidInput`; `NoValue` for an overflow.

Definition. The mean anomaly of a hyperbola is defined by M = e sinh H - H, the hyperbolic counterpart of Kepler's equation. The series form follows from e sinh H - H = (e - 1) H + e (sinh H - H) and the Taylor series of sinh. This function applies that definition.
