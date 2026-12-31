# Methods of src/three_body.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## cr3bp_mass_ratio

Calculates the mass ratio of the circular restricted three-body problem.

Equation: m = m2 / (m1 + m2), with m1 >= m2 > 0 (any one mass unit).

Steps: test m1 and m2 finite and above 0 and m2 <= m1; divide; test the result is finite.

Valid range: `InvalidInput` for a mass out of range or m2 above m1; `NoValue` for a non finite result.

Definition. The mass ratio is the mass of the smaller body over the total mass. This function applies that definition.

## cr3bp_acceleration

Calculates the acceleration of a body in the rotating frame of the circular restricted three-body problem.

Equation: in the units where the primary distance, the total mass and the angular rate are 1, with r1 = |(x + m, y, z)| and r2 = |(x - 1 + m, y, z)|: ax = 2 vy + x - (1 - m)(x + m) / r1^3 - m (x - 1 + m) / r2^3; ay = -2 vx + y (1 - (1 - m) / r1^3 - m / r2^3); az = -z ((1 - m) / r1^3 + m / r2^3).

Steps: test r and v finite and m in (0, 1/2]; form r1 and r2 and refuse a position at a body; form the two coefficients (1 - m) / r1^3 and m / r2^3; fill the three components; test each is finite.

Valid range: r, v finite; m finite in (0, 1/2]; r not at a body (`InvalidInput`); `NoValue` for a non finite result.

Derivation. In the frame that turns with the unit rate w = (0, 0, 1), with the masses 1 - m at (-m, 0, 0) and m at (1 - m, 0, 0), the acceleration is a = -2 w x v - w x (w x r) + g, where g is the gravity. Here w x v = (-vy, vx, 0) so -2 w x v = (2 vy, -2 vx, 0), and w x (w x r) = (-x, -y, 0), so the centrifugal term is (x, y, 0). The gravity is g = -(1 - m)(r + (m, 0, 0))/r1^3 - m (r - (1 - m, 0, 0))/r2^3 with r1 = |(x + m, y, z)| and r2 = |(x - 1 + m, y, z)|. The components are ax = 2 vy + x - (1 - m)(x + m)/r1^3 - m (x - 1 + m)/r2^3, ay = -2 vx + y - (1 - m) y/r1^3 - m y/r2^3 = -2 vx + y (1 - (1 - m)/r1^3 - m/r2^3) and az = -z ((1 - m)/r1^3 + m/r2^3), the equations of the code. A position at a body (r1 or r2 equal to 0) has no value.

## jacobi_constant

Calculates the Jacobi constant of a state of the circular restricted three-body problem.

Equation: C = x^2 + y^2 + 2 (1 - m) / r1 + 2 m / r2 - v^2, with the units and distances of `cr3bp_acceleration`.

Steps: test r, v and m; form r1 and r2; form the square of the speed; return the sum; test it is finite.

Valid range: as `cr3bp_acceleration`.

Derivation. Start from the acceleration of `cr3bp_acceleration`. With U = (x^2 + y^2)/2 + (1 - m)/r1 + m/r2 the acceleration is a = (2 vy, -2 vx, 0) + grad U (the gradient of (x^2 + y^2)/2 is (x, y, 0), and the gradient of (1 - m)/r1 is -(1 - m)(x + m, y, z)/r1^3, and the same for m/r2). The product v.(2 vy, -2 vx, 0) = 2 vx vy - 2 vy vx = 0, so v.a = v.grad U = dU/dt along the motion. Then d(v^2/2)/dt = v.a = dU/dt, and C = 2 U - v^2 is constant. In the code C = x^2 + y^2 + 2 (1 - m)/r1 + 2 m/r2 - v^2.

## lagrange_points

Calculates the five libration points of the circular restricted three-body problem.

Equation: L4 and L5 are at (1/2 - m, +-sqrt(3)/2, 0). For L1, L2 and L3 the position on the x axis is the root of the collinear equilibrium equation, written in the distance g from the smaller body (L1, L2) or from the larger body (L3).

Steps: test m in (0, 1/2]; solve three equations by a safeguarded Newton iteration (a bracket in (0, 1), a Newton step, a bisection step when Newton leaves the bracket, stop at a step of 2 epsilon |g|, at most 200 steps) with start values (m/3)^(1/3) for L1 and L2 and 1 - 7m/12 for L3; place L1 at 1 - m - g1, L2 at 1 - m + g2 and L3 at -m - g3.

Valid range: m finite in (0, 1/2] (`InvalidInput`); `NoValue` when an iterate is not finite or the collinear points cannot be distinguished from a body in the caller precision; `NoConvergence` after 200 steps.

Resolution limit. The leading L1/L2 separation is g = (m/3)^(1/3). When both 1-g and 1+g round to 1, the coordinates cannot resolve that separation. Refuse the call before Newton evaluation; also check the final ordering -m < L1.x < 1-m < L2.x and L3.x < -m. This limit follows the representability of the returned coordinates, rather than a fixed mass cutoff.

Derivation. An equilibrium is a rest point with v = 0 and a = 0, so by `cr3bp_acceleration` it is a zero of grad U, with U = (x^2 + y^2)/2 + (1 - m)/r1 + m/r2. Put A = (1 - m)/r1^3 and B = m/r2^3. Off the x axis (y not 0) the y component gives A + B = 1 and the z component gives z = 0. The x component gives x = A (x + m) + B (x - 1 + m) = (A + B) x + m (A + B) - B = x + m - B, so B = m, r2 = 1, A = 1 - m, r1 = 1. From (x + m)^2 + y^2 = 1 = (x - 1 + m)^2 + y^2 we get x + m = 1/2, so x = 1/2 - m and y = +-sqrt(3)/2: the points L4 and L5. On the x axis (y = z = 0) dU/dx = x - (1 - m)(x + m)/|x + m|^3 - m (x - 1 + m)/|x - 1 + m|^3. Its derivative is 1 + 2 (1 - m)/|x + m|^3 + 2 m/|x - 1 + m|^3 > 0, so dU/dx is increasing in each of the three intervals x < -m, -m < x < 1 - m and x > 1 - m. In each interval it goes from minus infinity to plus infinity (near a body the term of that body gives plus or minus infinity; far away it behaves like x), so there is one root in each interval: L3, L1 and L2. The code writes the root in the distance g from the smaller body (L1, L2) or from the larger body (L3), solves it by a safeguarded Newton iteration in a bracket in (0, 1), and places L1 = 1 - m - g1, L2 = 1 - m + g2, L3 = -m - g3.

## cr3bp_angular_rate

Calculates the angular rate of the rotating frame.

Equation: n = sqrt(mu_total / a^3) (rad/s for mu_total in m^3/s^2 and a in m).

Steps: test mu_total and a finite and above 0; form the root; test it is finite.

Valid range: `InvalidInput` out of range; `NoValue` for a non finite result.

Definition. The two primaries on a circular orbit of radius a turn at the mean motion n = sqrt(mu_total / a^3) (Kepler's third law); the rotating frame turns with them. This function applies that definition.

## cr3bp_to_si

Changes a state from the scaled units to SI units.

Equation: r = a r', v = a n v' (length a, rate n).

Steps: test a and n above 0 and the state finite; multiply the position by a and the velocity by a n; test each result is finite.

Valid range: `InvalidInput` for a, n or the state; `NoValue` for a non finite result.

Definition. The scaled length unit is a and the scaled time unit is 1 / n, so a speed unit is a n. This function multiplies by these units.

## cr3bp_from_si

Changes a state from SI units to the scaled units.

Equation: r' = r / a, v' = v / (a n).

Steps: test as `cr3bp_to_si`; divide the position by a and the velocity by a n; test each result is finite.

Valid range: as `cr3bp_to_si`.

Definition. This is the inverse of `cr3bp_to_si`; the scaled units are a and 1 / n.

## cr3bp_time_to_si

Changes a time from the scaled unit to seconds.

Equation: t_SI = t' / n.

Steps: test t finite and n above 0; divide; test the result is finite.

Valid range: `InvalidInput` for t or n; `NoValue` for a non finite result.

Definition. The scaled time unit is 1 / n seconds, so a scaled time t' is t' / n seconds.

## cr3bp_time_from_si

Changes a time from seconds to the scaled unit.

Equation: t' = t_SI n.

Steps: test t finite and n above 0; multiply; test the result is finite.

Valid range: `InvalidInput` for t or n; `NoValue` for a non finite result.

Definition. This is the inverse of `cr3bp_time_to_si`.
