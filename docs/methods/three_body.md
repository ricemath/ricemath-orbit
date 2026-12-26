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

Source. These are the standard equations of motion of the restricted problem. No source was read for this row, so the function stays in the gap list.

## jacobi_constant

Calculates the Jacobi constant of a state of the circular restricted three-body problem.

Equation: C = x^2 + y^2 + 2 (1 - m) / r1 + 2 m / r2 - v^2, with the units and distances of `cr3bp_acceleration`.

Steps: test r, v and m; form r1 and r2; form the square of the speed; return the sum; test it is finite.

Valid range: as `cr3bp_acceleration`.

Source. The Jacobi integral of the restricted problem. No source was read for this row, so the function stays in the gap list.

## lagrange_points

Calculates the five libration points of the circular restricted three-body problem.

Equation: L4 and L5 are at (1/2 - m, +-sqrt(3)/2, 0). For L1, L2 and L3 the position on the x axis is the root of the collinear equilibrium equation, written in the distance g from the smaller body (L1, L2) or from the larger body (L3).

Steps: test m in (0, 1/2]; solve three equations by a safeguarded Newton iteration (a bracket in (0, 1), a Newton step, a bisection step when Newton leaves the bracket, stop at a step of 2 epsilon |g|, at most 200 steps) with start values (m/3)^(1/3) for L1 and L2 and 1 - 7m/12 for L3; place L1 at 1 - m - g1, L2 at 1 - m + g2 and L3 at -m - g3.

Valid range: m finite in (0, 1/2] (`InvalidInput`); `NoValue` when an iterate is not finite; `NoConvergence` after 200 steps.

Source. The libration points are the equilibria of the restricted problem; the collinear equations are the standard ones. No source was read for this row, so the function stays in the gap list.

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
