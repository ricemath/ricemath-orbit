Implement Lambert minimum-energy and parabolic transfer bounds within the assigned file set.
Start with a failing Rust integration test, then generate independent high-precision oracle data.
Preserve existing Lambert behavior and validate both float widths and no_std builds.
Run the project gate and record outcomes here.
Initial focused test fails as required: both new public functions are absent. Next implement shared bound geometry and independent oracle generation.
Implemented APIs and full oracle replay/property tests; generator computes both routes at 60 digits, including short-angle conditioning. Next run replay and lint.
Oracle replay exposed near-zero-angle precision loss in direct asin; replaced it with complementary atan2 and factored the parabolic cube difference, without changing bounds.
Near-antipodal f32 energy-sign properties exceed the existing Lambert velocity resolution; retain full O/X extremes and test P separately on 1..170 degree geometries in both precisions.
Focused tests pass in default and no-default-features modes (4 tests each, 0.01 s); clippy is clean. Full gate is running; shared-file scope and whitespace checks next.
Completed: full tools/gate.sh ends GATE GREEN, including both host modes, rustdoc and microcontroller no_std build. Regeneration reproduces both data hashes exactly; all requested work is written, and no shared source file changed.
