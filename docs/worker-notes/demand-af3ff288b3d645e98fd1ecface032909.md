Implement the departure, phasing, and rendezvous formulas within the authorized maneuver module.
Add an independent high-precision oracle generator and replay tests for both float types.
Demonstrate that the tests fail before implementation, then run focused tests and the project gate.
Preserve shared files and generated fixture infrastructure; record progress here.
- 2026-12-01T16:07:07Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-af3ff288b3d645e98fd1ecface032909.md.
Generated both precision files and observed the required missing-API test failure before implementation. Added stable formulas and the new spec; now checking replay and lint compatibility.
Both oracle replays now pass. Exact zero-phase burns are handled analytically in the oracle; cancellation-damaged route X values are omitted by the existing C13 rule. Finishing lint and boundary coverage before the full gate.
Focused tests pass in default and no-default-features modes, including phase boundaries and maximum u32 revolutions. The first gate stopped at a Python string-format lint; corrected it without changing lint settings. Running the gate again.
Completed all three maneuver APIs, the generator, both data files, and replay/property tests. Focused tests passed in both feature modes; the full gate ended GATE GREEN, including the microcontroller no_std build. Oracle regeneration is byte-identical; final scope and whitespace checks passed.
