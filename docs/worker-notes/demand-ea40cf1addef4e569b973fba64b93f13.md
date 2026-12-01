Continue the existing Lambert implementation and preserve its acceptance criteria.
Reproduce both replay failures before editing numerical code.
Limit implementation changes to the Lambert source, tests and spec; keep this required record.
Run focused Rust tests, no_std tests and the declared project gate.
Reproduced 22 f64 and 24 f32 failing replay rows; replacing cancelling half-angle geometry and hyperbolic time expressions with algebraic equivalents.
Stable time evaluation removed all long-way failures; remaining cancellation is in near-antipodal radial velocities and tiny positive y. Added plane decomposition and a y coordinate for short hyperbolic psi.
Both fixture replays now pass unchanged. Gate found only an oversized public function; extracting the plane velocity calculation and adding independent propagation regression coverage.
