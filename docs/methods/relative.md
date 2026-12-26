# Methods of src/relative.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## cw_state_transition

Calculates the 6x6 Clohessy-Wiltshire state transition matrix for a circular reference orbit.

Equation: with nt = n t, s = sin nt, c = cos nt, the matrix maps the relative state (x, y, z, vx, vy, vz) at 0 to the state at t. For the position rows: x = (4 - 3c) x0 + (s/n) vx0 + (2(1 - c)/n) vy0; y = 6(s - nt) x0 + y0 - (2(1 - c)/n) vx0 + ((4s - 3nt)/n) vy0; z = c z0 + (s/n) vz0. The velocity rows are the time derivatives, and z-rows are decoupled. n is the mean motion in rad/s, t in s. The frame is radial (x), along-track (y), cross-track (z).

Steps: test n and t; compute nt, c, s and 1 - c as 2 sin^2(nt/2); fill the 36 entries; test each entry is finite.

Valid range: n finite and above 0, t finite (`InvalidInput`); `NoValue` for a non finite entry.

Derivation. Take the relative motion near a circular orbit of the mean motion n in the frame that turns with n (x radial, y along-track, z cross-track). Keep the linear part of the difference of the gravity: x'' - 2 n y' - 3 n^2 x = 0, y'' + 2 n x' = 0, z'' + n^2 z = 0. The z equation is a harmonic oscillator: z = z0 cos nt + (vz0/n) sin nt, vz = -n z0 sin nt + vz0 cos nt (the c and s/n entries of the code). The second equation integrates to y' + 2 n x = v0y + 2 n x0 (a constant). Put y' = v0y + 2 n x0 - 2 n x in the first: x'' + n^2 x = 2 n (v0y + 2 n x0). The solution is the particular constant 2 (v0y + 2 n x0)/n plus a homogeneous part, so x = 4 x0 + 2 v0y/n - (3 x0 + 2 v0y/n) cos nt + (v0x/n) sin nt, which is x = (4 - 3c) x0 + (s/n) vx0 + (2 (1 - c)/n) vy0 with c = cos nt, s = sin nt (check: x(0) = x0, x'(0) = v0x). Integrate y' = v0y + 2 n x0 - 2 n x: y = y0 + (v0y + 2 n x0 - 8 n x0 - 4 v0y) t + 2 (3 x0 + 2 v0y/n)(sin nt) - (2 v0x/n)(1 - cos nt), which is y = 6 (s - nt) x0 + y0 - (2 (1 - c)/n) vx0 + ((4 s - 3 nt)/n) vy0. The velocity rows are the time derivatives of the position rows. The 6 by 6 matrix is this solution in the state order (x, y, z, vx, vy, vz); `1 - c` is evaluated as 2 sin^2(nt/2) in the code, the same number.

## cw_propagate

Propagates a relative state with the Clohessy-Wiltshire matrix.

Equation: s(t) = M(n, t) s0, with s = (r, v) of six components.

Steps: test n, t, r0 and v0; build M with `cw_state_transition`; multiply M by (r0, v0) row by row (sum of the six products in column order); test each result is finite; return (r, v).

Valid range: n finite and above 0; t finite; r0 and v0 three finite components (`InvalidInput`); `NoValue` for a non finite result.

Definition. A linear state transition matrix maps the state at 0 to the state at t by a matrix-vector product. This function forms that product; the matrix comes from `cw_state_transition`.

## cw_two_impulse

Calculates the two velocity changes of a rendezvous in a fixed flight time.

Equation: the first burn dv1 = w - v0 gives the velocity w at which the position reaches the origin at tof with the Clohessy-Wiltshire matrix; w is the solution of the 2x2 in-plane system (rows 1 and 2 of the position block) and w_z = -n c z0 / s for the cross-track axis. The second burn dv2 = -v(tof) cancels the arrival velocity.

Steps: test n, tof, r0, v0; form nt, s, c, 1 - c; form the determinant det = 8(1 - c) - 3 nt s of the in-plane block; refuse when nt > 1 and |det| or |s| is at most sqrt(epsilon), or when s is 0; solve the 2x2 system by Cramer's rule; add the cross-track part; evaluate the arrival velocity with the velocity rows of the matrix; test every component is finite.

Valid range: n finite and above 0; tof finite and above 0; r0 and v0 finite (`InvalidInput`); `NoValue` when the position block is singular (n tof near k pi or a root of det) or a result is not finite.

Derivation. The position after tof from the state (r0, w) is r(tof) = Phi_rr r0 + Phi_rv w with the position blocks of the matrix of `cw_state_transition`. The two-impulse transfer asks r(tof) = 0, so Phi_rv w = -Phi_rr r0; the first burn is dv1 = w - v0. The in-plane part (x, y) is a 2 by 2 system with the block [[s/n, 2 (1 - c)/n], [-2 (1 - c)/n, (4 s - 3 nt)/n]] whose determinant is (4 s^2 - 3 nt s + 4 (1 - c)^2)/n^2 = (8 (1 - c) - 3 nt s)/n^2 (using s^2 + c^2 = 1); the code solves it by Cramer's rule and refuses a determinant near zero. The cross-track part is the 1 by 1 equation c z0 + (s/n) w_z = 0, so w_z = -n c z0/s. The arrival velocity v(tof) comes from the velocity rows of the matrix with the state (r0, w), and the second burn dv2 = -v(tof) brings the relative velocity to zero.

## hill_drift_per_orbit

Calculates the along-track drift per orbit caused by a difference of semi-major axis.

Equation: drift = -3 pi da (length unit of da), per orbit.

Steps: test da is finite; return -3 pi da; test the result is finite.

Valid range: da finite. `InvalidInput` otherwise; `NoValue` for a non finite result.

Derivation. The rate of `hill_drift_rate` is -(3/2) n da. One orbit takes 2 pi/n, so the drift in one orbit is -(3/2) n da (2 pi/n) = -3 pi da, in the length unit of da.

## hill_drift_rate

Calculates the along-track drift rate caused by a difference of semi-major axis.

Equation: rate = -(3/2) n da (length unit of da per second).

Steps: test n and da; return -(3/2) n da; test the result is finite.

Valid range: n finite and above 0; da finite. `InvalidInput` otherwise; `NoValue` for a non finite result.

Derivation. The along-track equation of the linear relative motion is y'' + 2 n x' = 0, so y' = v0y + 2 n x0 - 2 n x (see `cw_state_transition`). The radial motion is x = xc + (oscillating part with zero mean) with the centre xc = 4 x0 + 2 v0y/n. The mean along-track rate is therefore v0y + 2 n x0 - 2 n xc = v0y + 2 n x0 - 8 n x0 - 4 v0y = -3 v0y - 6 n x0 = -(3/2) n xc. For an orbit with the semi-major axis larger by da the centre of the relative orbit is xc = da. The same follows from n proportional to a^(-3/2): dn = -(3/2)(n/a) da, and the along-track rate is a dn = -(3/2) n da (a larger orbit is slower, so the rate is negative for da > 0). The unit is the length unit of da per second.
