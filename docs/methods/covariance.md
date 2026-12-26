# Methods of src/covariance.rs

What each public function does inside. Written from the code. Generated files do not use this page.

## state_transition_matrix

Calculates the 6x6 matrix of partial derivatives of the two-body state at dt with respect to the state at 0.

Equation: M = d(r, v)(dt) / d(r0, v0). The state at dt is r = f r0 + g v0, v = fdot r0 + gdot v0, with the universal-variable functions f, g, fdot, gdot of the root chi of the universal Kepler equation.

Steps: test r0 (not zero), v0, dt and mu; seed the six state components as dual numbers with a gradient of six entries; form r0, r0.v, alpha = 2 / r0 - v^2 / mu; find chi by `universal_anomaly`; use the implicit function rule dchi = -(dF/dp) / (dF/dchi), with the slope of the universal Kepler function F at the root, to give chi a gradient (the code requires dF/dchi > 0); form psi = alpha chi^2 and the Stumpff values with their derivatives (a series for |psi| < 1, a closed form otherwise); form f, g, r, fdot and gdot in dual numbers; the gradients of the six outputs are the rows of M; test they are finite.

Valid range: r0 not zero and finite, v0 and dt finite, mu finite and above 0 (`InvalidInput`); `NoValue` for a slope not above 0 or a non finite entry; the errors of `universal_anomaly`.

Derivation. The state after dt is r = f r0 + g v0 and v = fdot r0 + gdot v0 (see `propagate`), with f, g, fdot, gdot functions of the root chi of the time equation F(chi; r0, v0, dt) = sqrt(mu) dt. Let p stand for any of the six state components. Differentiate the time equation at constant dt: (dF/dchi) dchi/dp + dF/dp = 0, so dchi/dp = -(dF/dp)/(dF/dchi), where dF/dchi = sqrt(mu) |r| > 0. Then the chain rule on f, g, fdot, gdot, on psi = alpha chi^2, on alpha = 2/r0 - v0^2/mu, and on the Stumpff functions (termwise from the series c_k = sum (-psi)^j/(2 j + k)!) gives the derivative of each component of r and v. The code evaluates this with forward-mode dual numbers, which apply exactly these chain rules, and the gradients of the six outputs are the six rows of M. The flow of a Hamiltonian system is symplectic, M^T J M = J with J the matrix [[0, I], [-I, 0]]; this is the check used in the test, and the determinant of M is 1.

## propagate_covariance

Propagates a covariance matrix with the state transition matrix.

Equation: P' = M P M^T, with M from `state_transition_matrix` and P a 6x6 covariance.

Steps: build M; test P has a finite non negative diagonal and is symmetric within 64 epsilon; form M P M^T with P read from its upper triangle, fill the result symmetrically; test it is finite.

Valid range: the ranges of `state_transition_matrix`; `InvalidInput` for a cov that is not finite, has a negative diagonal or is not symmetric; `NoValue` for a non finite result.

Derivation. For the small error d0 of the state at 0 with covariance P = E[d0 d0^T], the first-order error at dt is d = M d0. Then P' = E[d d^T] = E[M d0 d0^T M^T] = M E[d0 d0^T] M^T = M P M^T, because M does not depend on the random error.

## propagate_covariance_with_noise

Propagates a covariance matrix and adds process noise.

Equation: P' = M P M^T + Q.

Steps: as `propagate_covariance`, test Q the same way, then add Q (read from its upper triangle) to each entry of M P M^T; test the result is finite.

Valid range: as `propagate_covariance`, and Q finite, symmetric with no negative diagonal.

Derivation. With an independent additive error w of covariance Q, d = M d0 + w, so E[d d^T] = M P M^T + Q; the cross terms vanish because w and d0 are independent with zero mean.
