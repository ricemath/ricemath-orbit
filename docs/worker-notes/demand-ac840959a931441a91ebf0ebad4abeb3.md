Implement Lambert minimum-energy and parabolic transfer bounds within the assigned file set.
Start with a failing Rust integration test, then generate independent high-precision oracle data.
Preserve existing Lambert behavior and validate both float widths and no_std builds.
Run the project gate and record outcomes here.
Initial focused test fails as required: both new public functions are absent. Next implement shared bound geometry and independent oracle generation.
Implemented APIs and full oracle replay/property tests; generator computes both routes at 60 digits, including short-angle conditioning. Next run replay and lint.
