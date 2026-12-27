# Methods of src/equinoctial.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## equinoctial_to_state

Calculates the position and velocity from the modified equinoctial elements (p, f, g, h, k, l).

Equation: s2 = 1 + h^2 + k^2; fhat = [1 - k^2 + h^2, 2hk, -2k] / s2; ghat = [2hk, 1 + k^2 - h^2, 2h] / s2; w = 1 + f cos l + g sin l; r = p / w (cos l fhat + sin l ghat); v = sqrt(mu/p) (-(g + sin l) fhat + (f + cos l) ghat).

Steps: check the inputs; reject w <= 0; form the two frame vectors; form the position and velocity from the equations.

Valid range: p, mu > 0; f, g, h, k, l finite. Errors: `InvalidInput` (named field); `NoValue` for w <= 0.

Derivation. Start from the rotation Rz(raan) Rx(i) Rz(-raan) of the equinoctial frame, which takes the x and y axes to fhat and ghat. With t = tan(i/2): cos i = (1 - t^2)/(1 + t^2) and sin i = 2 t/(1 + t^2). Writing h = t cos raan and k = t sin raan and multiplying the three matrices gives, with s2 = 1 + h^2 + k^2, fhat = (1 - k^2 + h^2, 2 h k, -2 k)/s2 and ghat = (2 h k, 1 + k^2 - h^2, 2 h)/s2 (the third axis is (2 k, -2 h, 1 - h^2 - k^2)/s2). In this frame the orbit has the polar angle L = lp + nu, because lp = raan + argp, and the conic r = p/(1 + e cos nu). Since e cos nu = e cos(L - lp) = f cos L + g sin L, r = p/w with w = 1 + f cos L + g sin L; w <= 0 is not on the conic and is rejected. The position is r (cos L fhat + sin L ghat). The velocity has the radial part sqrt(mu/p) e sin nu with e sin nu = f sin L - g cos L and the transverse part sqrt(mu/p) w. Radial direction rhat = cos L fhat + sin L ghat and transverse direction that = -sin L fhat + cos L ghat give v = sqrt(mu/p)((f sin L - g cos L) rhat + w that), whose fhat component is sqrt(mu/p)((f sin L - g cos L) cos L - w sin L) = -sqrt(mu/p)(g + sin L) after expanding, and whose ghat component is sqrt(mu/p)(f + cos L). That is the form of the code.

## state_to_equinoctial

Calculates the modified equinoctial elements from a position and a velocity.

Equation: hv = r x v; p = |hv|^2 / mu; c = |hv| + hz (or (hx^2 + hy^2) / (|hv| - hz) when hz < 0); h = -hy / c; k = hx / c; (fhat, ghat) from h and k as in `equinoctial_to_state`; ev = v x hv / mu - r / |r|; f = ev . fhat; g = ev . ghat; l = atan2(r . ghat, r . fhat).

Steps: check the inputs; form the angular momentum and reject hv = 0; reject c = 0 (inclination pi, where the set is singular); form the frame, the eccentricity vector and the elements; put l in [0, 2 pi); the result passes a finite check.

Valid range: r, v finite; mu > 0. Errors: `InvalidInput`; `NoValue` for w <= 0, h = 0 and i = pi.

Derivation. The starting equations are those of `equinoctial_to_state` and of two-body motion: hv = r x v, p = |hv|^2/mu, ev = v x hv/mu - r/|r|. The unit normal of the frame of `equinoctial_to_state` is (2 k, -2 h, 1 - h^2 - k^2)/s2 with s2 = 1 + h^2 + k^2. Its z component is hz/|hv| = (1 - h^2 - k^2)/s2, so 1 + hz/|hv| = 2/s2. Then hx/(|hv| + hz) = (2 k/s2)/(2/s2) = k and -hy/(|hv| + hz) = (2 h/s2)/(2/s2) = h, the equations of the code with c = |hv| + hz. For hz < 0 the code writes c as (hx^2 + hy^2)/(|hv| - hz), the same number (because (|hv| + hz)(|hv| - hz) = hx^2 + hy^2), to avoid cancellation. c = 0 means i = pi, where h and k are infinite, and the code rejects it. Then f = ev.fhat and g = ev.ghat, because ev points to the pericentre with the components (e cos lp, e sin lp) in the frame, and L = atan2(r.ghat, r.fhat), because r = |r| (cos L fhat + sin L ghat). L is put in [0, 2 pi).

## classical_to_equinoctial

Calculates the modified equinoctial elements from the classical elements.

Equation: f = e cos(argp + raan); g = e sin(argp + raan); h = tan(i/2) cos raan; k = tan(i/2) sin raan; l = raan + argp + nu; p is unchanged.

Steps: check the inputs; form t = tan(i/2); form the five quantities; the result passes a finite check.

Valid range: p > 0; e >= 0; i in [0, pi]; angles finite. Errors: `InvalidInput`; `NoValue` when an element is not finite (i = pi).

Derivation. The modified equinoctial set is defined by p, f = e cos(argp + raan), g = e sin(argp + raan), h = tan(i/2) cos raan, k = tan(i/2) sin raan and L = raan + argp + nu. The code applies the definition: t = tan(i/2), then f, g, h, k, L with the angle sum lp = argp + raan; p is copied. The set has no singularity at e = 0 or i = 0 because f, g are the components of the eccentricity vector (length e, direction lp) and h, k are the components of a vector of length tan(i/2) in the direction raan.

## equinoctial_to_classical

Calculates the classical elements from the modified equinoctial elements.

Equation: e = sqrt(f^2 + g^2); i = 2 atan(sqrt(h^2 + k^2)); raan = atan2(k, h); longitude of periapsis lp = atan2(g, f) (0 when e = 0); argp = lp - raan; nu = l - lp.

Steps: form e and t = hypot(h, k); form raan (0 when t = 0), lp, and the other elements; put raan and argp in [0, 2 pi) and nu in (-pi, pi]. The function checks no input; a nonfinite e gives `NoValue`.

Valid range: any finite element set. Errors: `NoValue` for a nonfinite e.

Derivation. Invert the definition f = e cos lp, g = e sin lp, h = t cos raan, k = t sin raan with lp = argp + raan and t = tan(i/2). Then e = sqrt(f^2 + g^2) (hypot), lp = atan2(g, f) and t = hypot(h, k), so i = 2 atan(t), which lies in [0, pi). raan = atan2(k, h), and argp = lp - raan. The true anomaly is nu = L - lp. Conventions: for e = 0 the code takes lp = 0, and for t = 0 it takes raan = 0, the same as `state_to_classical`. raan and argp are reduced to [0, 2 pi), nu to (-pi, pi].

## mean_longitude_from_true

Calculates the mean longitude from the true longitude for the eccentricity vector (f, g).

Equation: e = hypot(f, g); s = sqrt(1 - e^2); F = L + 2 atan2(g cos L - f sin L, 1 + s + f cos L + g sin L); mean longitude = F - f sin F + g cos F.

Steps: check the inputs and e < 1; put L in [0, 2 pi); return L when e = 0; form the eccentric longitude F; form the mean longitude; put it in [0, 2 pi).

Valid range: f, g finite with e < 1. Errors: `InvalidInput`; `NoValue`.

Derivation. Let lp = argp + raan, nu = L - lp and F = E + lp the eccentric longitude. Start from the result for `eccentric_from_true`: E = nu - 2 atan(beta sin nu/(1 + beta cos nu)) with beta = e/(1 + s), s = sqrt(1 - e^2), so the fraction is e sin nu/(1 + s + e cos nu). Since f = e cos lp and g = e sin lp: e sin nu = e sin(L - lp) = f sin L - g cos L and e cos nu = f cos L + g sin L. Adding lp to E gives F = L - 2 atan2(f sin L - g cos L, 1 + s + f cos L + g sin L) = L + 2 atan2(g cos L - f sin L, 1 + s + f cos L + g sin L), the form of the code. Kepler's equation M = E - e sin E becomes, after adding lp to both sides and using e sin E = e sin(F - lp) = f sin F - g cos F... with e sin(F - lp) = e sin F cos lp - e cos F sin lp = f sin F - g cos F, the mean longitude lambda = M + lp = F - f sin F + g cos F. For e = 0 the code returns L.

## eccentric_longitude_from_mean

Calculates the eccentric longitude F from the mean longitude lambda for the eccentricity vector (f, g).

Equation: F - f sin F + g cos F = lambda.

Steps: check the inputs; put lambda in [0, 2 pi); return it when e = 0; start at F = lambda with the bracket [lambda - e, lambda + e]; take Newton steps with the derivative 1 - f cos F - g sin F; if a step leaves the bracket, take the midpoint; stop when the residual is 0 or the step is at most 2 eps |F|; give up with `NoConvergence` after 100 steps.

Valid range: f, g finite with e < 1. Errors: `InvalidInput`; `NoConvergence`.

Derivation. Start from Kepler's equation M = E - e sin E, derived for `eccentric_from_mean`. Add lp = argp + raan to both sides and put F = E + lp: lambda = M + lp = F - e sin(F - lp) = F - e (sin F cos lp - cos F sin lp) = F - f sin F + g cos F, with f = e cos lp and g = e sin lp. The function lambda(F) = F - f sin F + g cos F has the derivative 1 - f cos F - g sin F = 1 - e cos E >= 1 - e > 0, so it is increasing and the root is unique. The bracket [lambda - e, lambda + e] holds because |f sin F - g cos F| = e |sin E| <= e. The Newton step uses the derivative above; a step outside the bracket is replaced by the midpoint, so the loop converges. For e = 0, F = lambda.

## true_longitude_from_mean

Calculates the true longitude from the mean longitude for the eccentricity vector (f, g).

Equation: F from `eccentric_longitude_from_mean`; lp = atan2(g, f); L = true_from_eccentric(F - lp, e) + lp.

Steps: solve for F; return F when e = 0; shift by the longitude of periapsis lp; apply the ellipse map of `true_from_eccentric`; put the sum in [0, 2 pi).

Valid range: f, g finite with e < 1. Errors: `InvalidInput`; `NoConvergence`; `NoValue`.

Derivation. Solve lambda = F - f sin F + g cos F for the eccentric longitude F by `eccentric_longitude_from_mean`. With lp = atan2(g, f) the eccentric anomaly is E = F - lp, and the true anomaly nu = true_from_eccentric(E, e), derived there. The true longitude is L = nu + lp, because L = raan + argp + nu. For e = 0 the code returns F. The sum is put in [0, 2 pi).
