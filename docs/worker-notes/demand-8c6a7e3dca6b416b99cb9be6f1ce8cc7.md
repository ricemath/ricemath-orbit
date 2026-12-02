Implement the four conic-point functions in classical.rs without changing shared APIs.
Start with a failing Rust integration test, then generate independent oracle data.
Validate f64 and f32, state properties, input errors, and no_std behavior.
Run the project gate and preserve the authorized file set.
Initial circular-point test failed on the base with four unresolved imports, as required. CodeGraph status points to this checkout but has zero symbols; direct file reads supply the missing context.
Implemented the four functions with ordered input checks and documented errors. Generated 120 valid and 17 error rows per type from mpmath, checked through Cartesian states and numpy; added replay and property tests.
Both oracle replays and no_std focused tests pass. Corrected a property test that assumed f32 libm acos(-1) equals rounded pi bit-for-bit; fixed Python lint and split domain tests for cognitive-complexity limits.
Finished: all five conic-point tests pass in default and no_std modes; 137 generated rows per type meet their bounds/errors. The full project gate ended GATE GREEN, including lint, all importing tests, rustdoc and the microcontroller build. Only task paths and this required notes file changed.
