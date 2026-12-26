# Methods of src/maneuver.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## hohmann

Calculates the two burns and the time of the Hohmann transfer between two circular coplanar orbits of radii r1 and r2.

Equation: dv1 = sqrt(mu/r1) (sqrt(2 r2/(r1 + r2)) - 1); dv2 = sqrt(mu/r2) (1 - sqrt(2 r1/(r1 + r2))); tof = pi sqrt(a^3 / mu) with a = (r1 + r2) / 2.

Steps: check the inputs; form s = r1 + r2 and d = (r2 - r1) / s; form the quotient forms dv1 = sqrt(mu/r1) d / (sqrt(2 r2 / s) + 1) and dv2 = sqrt(mu/r2) d / (1 + sqrt(2 r1 / s)); form the half period. The quotient forms equal the equations above because q^2 - 1 = d for q = sqrt(2 r2 / s) and 1 - q'^2 = d for q' = sqrt(2 r1 / s); they avoid the subtraction when r1 and r2 are close.

Valid range: radii and mu finite and > 0. Errors: `InvalidInput` (named field); `NoValue` for a nonfinite result.

Derivation. Start from the vis-viva equation v^2 = mu (2/r - 1/a), the circular speed sqrt(mu/r), and the period of an ellipse 2 pi sqrt(a^3/mu). The transfer ellipse touches r1 and r2, so 2a = r1 + r2. At r1 the speed on the ellipse is sqrt(mu (2/r1 - 2/(r1 + r2))) = sqrt(mu/r1) sqrt(2 r2/(r1 + r2)); subtracting the circular speed sqrt(mu/r1) gives dv1. At r2 the speed on the ellipse is sqrt(mu/r2) sqrt(2 r1/(r1 + r2)); the circular speed minus it gives dv2. The transfer is half an ellipse, so tof = pi sqrt(a^3/mu).

## bielliptic

Calculates the three burns and the time of the bi-elliptic transfer from radius r1 to r2 through the apoapsis radius rb.

Equation: from vis-viva on the two ellipses (a1 = (r1 + rb)/2, a2 = (r2 + rb)/2): dv1 = sqrt(mu/r1) (sqrt(2 rb/(r1 + rb)) - 1); dv2 = sqrt(2 mu / rb) (sqrt(r2/(r2 + rb)) - sqrt(r1/(r1 + rb))); dv3 = sqrt(mu/r2) (sqrt(2 rb/(r2 + rb)) - 1) with the sign of the code (negative: the last burn slows down for rb > r2); tof = pi (a1 sqrt(a1/mu) + a2 sqrt(a2/mu)).

Steps: check the inputs and rb >= max(r1, r2); evaluate the quotient forms of the code (d / (q + 1) forms, and a gap form for dv2 so that no digits cancel).

Valid range: radii and mu finite and > 0. Errors: `InvalidInput` (named field); `NoValue` for a nonfinite result. rb >= max(r1, r2) (`InvalidInput` for rb).

Derivation. Start from the energy equation v^2/2 - mu/r = -mu/(2 a), so v^2 = mu (2/r - 1/a). The transfer uses two ellipses with the apsides (r1, rb) and (rb, r2): a1 = (r1 + rb)/2, a2 = (r2 + rb)/2. At r1 the circle has the speed sqrt(mu/r1) and the first ellipse has v^2 = mu (2/r1 - 2/(r1 + rb)) = 2 mu rb/(r1 (r1 + rb)), so dv1 = sqrt(mu/r1)(sqrt(2 rb/(r1 + rb)) - 1). At rb the first ellipse has v^2 = 2 mu r1/(rb (r1 + rb)) and the second has v^2 = 2 mu r2/(rb (r2 + rb)), so dv2 = sqrt(2 mu/rb)(sqrt(r2/(r2 + rb)) - sqrt(r1/(r1 + rb))). At r2 the second ellipse has v^2 = 2 mu rb/(r2 (r2 + rb)) and the circle has mu/r2, so the burn has the size sqrt(mu/r2)(sqrt(2 rb/(r2 + rb)) - 1); the code gives it the sign of the speed change (negative when rb > r2, since the ellipse is faster than the circle). The time is half the period of each ellipse, T/2 = pi a sqrt(a/mu), so tof = pi (a1 sqrt(a1/mu) + a2 sqrt(a2/mu)). The quotient forms of the code are the same numbers with the differences written as (x - y) = (x^2 - y^2)/(x + y) to avoid cancellation.

## plane_change

Calculates the velocity change of a simple plane change by an angle at speed v.

Equation: dv = 2 v sin(angle / 2).

Steps: return 2 v sin(angle / 2) (the inputs are checked first).

Valid range: v >= 0; angle in [0, pi]. Errors: `InvalidInput`; `NoValue`.

Derivation. A plane change keeps the speed, so the velocity vectors before and after have the length v and the angle between them is the plane-change angle. They form an isosceles triangle with two sides v and the included angle a. By the law of cosines the third side is dv^2 = v^2 + v^2 - 2 v^2 cos a = 2 v^2 (1 - cos a) = 4 v^2 sin^2(a/2). Taking the root for a in [0, pi] (sin(a/2) >= 0) gives dv = 2 v sin(a/2).

## combined_plane_change

Calculates the velocity change of a burn that turns the plane by an angle and changes the speed from v1 to v2.

Equation: dv = sqrt((v1 - v2)^2 + 4 v1 v2 sin^2(angle / 2)).

Steps: form the lateral part 2 sqrt(v1 v2) sin(angle / 2); return hypot(v1 - v2, lateral).

Valid range: v1, v2 >= 0; angle in [0, pi]. Errors: `InvalidInput`; `NoValue`.

Derivation. The velocity before has length v1, the velocity after has length v2, and the angle between them is the plane-change angle a. By the law of cosines dv^2 = v1^2 + v2^2 - 2 v1 v2 cos a. Write -2 v1 v2 cos a = -2 v1 v2 + 2 v1 v2 (1 - cos a) = -2 v1 v2 + 4 v1 v2 sin^2(a/2). Then dv^2 = (v1 - v2)^2 + 4 v1 v2 sin^2(a/2), the sum of squares that `hypot` evaluates.

## departure_delta_v

Calculates the burn that leaves a circular orbit of radius r on a hyperbola with the excess speed v_inf.

Equation: dv = sqrt(v_inf^2 + 2 mu / r) - sqrt(mu / r).

Steps: form the circular speed vc = sqrt(mu / r) and the hyperbolic speed vh = hypot(v_inf, sqrt(2) vc); return (v_inf (v_inf / vh) + vc (vc / vh)) / (1 + vc / vh), the stable form of vh - vc.

Valid range: r, mu > 0; v_inf >= 0. Errors: `InvalidInput`; `NoValue`.

Derivation. The energy equation v^2/2 - mu/r = v_inf^2/2 (the energy of the hyperbola with the speed v_inf at infinity) gives the speed at the pericentre radius r: v^2 = v_inf^2 + 2 mu/r. The circular speed there is vc = sqrt(mu/r), so dv = sqrt(v_inf^2 + 2 mu/r) - sqrt(mu/r). With vh = sqrt(v_inf^2 + 2 vc^2) = hypot(v_inf, sqrt(2) vc), the difference is vh - vc = (vh^2 - vc^2)/(vh + vc) = (v_inf^2 + vc^2)/(vh + vc); dividing top and bottom by vh gives the form of the code (v_inf (v_inf/vh) + vc (vc/vh))/(1 + vc/vh), which has no cancellation for small v_inf.

## phasing

Calculates the two equal burns and the time of a phasing maneuver on a circular orbit of radius r that shifts the phase by `phase` radians in `revs` revolutions.

Equation: with fraction = -phase / (2 pi revs) the phasing orbit has the relative period 1 + fraction; its axis gap is gap = (1 + fraction)^(-2/3) - 1 (evaluated with ln_1p and exp_m1); dv = vc |gap| / (sqrt(1 - gap) + 1) with vc = sqrt(mu/r); tof = (2 pi revs - phase) r / vc.

Steps: check the inputs (|phase| below 2 pi); convert revs to the type; reject fraction <= -1 and gap >= 1; evaluate dv and tof; both burns have the same size.

Valid range: r, mu > 0; |phase| < 2 pi; revs >= 1. Errors: `InvalidInput`; `NoValue`.

Derivation. Start from the energy equation v^2 = mu (2/r - 1/a) and Kepler's third law (the period is proportional to a^(3/2)). The chaser flies revs turns on a phasing orbit that has its apsis at the circle r and the period T (1 + fraction), where T = 2 pi sqrt(r^3/mu) is the period of the circle. In revs turns the chaser gains the angle -2 pi revs fraction on the target, which must close the angle phase, so fraction = -phase/(2 pi revs). From T proportional to a^(3/2): a/r = (1 + fraction)^(2/3), so the code takes gap = r/a - 1 = (1 + fraction)^(-2/3) - 1 = expm1(-(2/3) ln1p(fraction)), which keeps its digits for a small phase. The energy equation at r on the phasing orbit gives v^2 = (mu/r)(2 - r/a) = vc^2 (1 - gap) with vc = sqrt(mu/r), so the burn is the size vc |1 - sqrt(1 - gap)| = vc |gap|/(sqrt(1 - gap) + 1). The same size is needed at the end of the orbit to return to the circle, so dv1 = dv2. The time is revs periods of the phasing orbit. The condition is that 1 + fraction > 0 and 1 - gap > 0 (the other apsis 2a - r is positive); otherwise the orbit does not exist. The time of flight is revs periods of the phasing orbit: revs T (1 + fraction) = T (revs - phase/(2 pi)) = (2 pi revs - phase) r/vc, because T = 2 pi r/vc.

## rendezvous_phase_angle

Calculates the lead angle of the target at the start of a Hohmann rendezvous from radius r1 to r2.

Equation: the angle is pi (1 - ((r1 + r2) / (2 r2))^(3/2)) written in the stable form -pi expm1((3/2) ln1p(offset)) with offset = (r1 - r2) / (2 r2).

Steps: form the offset; evaluate -pi expm1(1.5 ln1p(offset)).

Valid range: radii and mu finite and > 0. Errors: `InvalidInput` (named field); `NoValue` for a nonfinite result.

Derivation. The Hohmann ellipse between the circles r1 and r2 has a = (r1 + r2)/2 and the half period pi sqrt(a^3/mu), the flight time of the transfer; the chaser moves by pi in that time. The target on the circle r2 has the rate sqrt(mu/r2^3), so in that time it moves by pi sqrt(a^3/mu) sqrt(mu/r2^3) = pi (a/r2)^(3/2) = pi ((r1 + r2)/(2 r2))^(3/2). The target must lead the chaser at the departure by pi less this angle: lead = pi (1 - ((r1 + r2)/(2 r2))^(3/2)). The code writes (r1 + r2)/(2 r2) = 1 + offset with offset = (r1 - r2)/(2 r2), so the angle is pi (1 - (1 + offset)^(3/2)) = -pi expm1((3/2) ln1p(offset)); the angle is 0 for r1 = r2, and no digits cancel for r1 near r2.
