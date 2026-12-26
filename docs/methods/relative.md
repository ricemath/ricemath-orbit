# Methods of src/relative.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## cw_state_transition

Calculates the 6x6 Clohessy-Wiltshire state transition matrix for a circular reference orbit.

Equation: with nt = n t, s = sin nt, c = cos nt, the matrix maps the relative state (x, y, z, vx, vy, vz) at 0 to the state at t. For the position rows: x = (4 - 3c) x0 + (s/n) vx0 + (2(1 - c)/n) vy0; y = 6(s - nt) x0 + y0 - (2(1 - c)/n) vx0 + ((4s - 3nt)/n) vy0; z = c z0 + (s/n) vz0. The velocity rows are the time derivatives, and z-rows are decoupled. n is the mean motion in rad/s, t in s. The frame is radial (x), along-track (y), cross-track (z).

Steps: test n and t; compute nt, c, s and 1 - c as 2 sin^2(nt/2); fill the 36 entries; test each entry is finite.

Valid range: n finite and above 0, t finite (`InvalidInput`); `NoValue` for a non finite entry.

Source. The matrix is the closed-form solution of the linearised relative motion equations about a circular orbit. No source was read for this row, so the function stays in the gap list.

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

Source. The in-plane solve and the arrival velocity follow from the Clohessy-Wiltshire matrix of `cw_state_transition`. No source was read for this row, so the function stays in the gap list.

## hill_drift_per_orbit

Calculates the along-track drift per orbit caused by a difference of semi-major axis.

Equation: drift = -3 pi da (length unit of da), per orbit.

Steps: test da is finite; return -3 pi da; test the result is finite.

Valid range: da finite. `InvalidInput` otherwise; `NoValue` for a non finite result.

Source. The secular along-track term of the Clohessy-Wiltshire solution. No source was read for this row, so the function stays in the gap list.

## hill_drift_rate

Calculates the along-track drift rate caused by a difference of semi-major axis.

Equation: rate = -(3/2) n da (length unit of da per second).

Steps: test n and da; return -(3/2) n da; test the result is finite.

Valid range: n finite and above 0; da finite. `InvalidInput` otherwise; `NoValue` for a non finite result.

Source. The secular along-track term of the Clohessy-Wiltshire solution; `hill_drift_per_orbit` is this rate times 2 pi / n. No source was read for this row, so the function stays in the gap list.
