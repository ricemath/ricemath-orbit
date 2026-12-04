Implement the named MATLAB documentation, example, package builder and tests.
Read repository rules and existing bindings before editing.
Verify example text and isolated Octave package installation, then run the project gate.
Existing runner discovers new tests automatically; Octave and MEX tools are available.
Added failing documentation and package tests, then implemented the example and package builder.
Building the MEX gateway; next check lint, documented output and isolated installation.
Documentation and API table are written; miss_hit style, lint and metrics pass.
Focused Octave tests are running, including changed-output detection and package installation.
Focused docs tests pass (2/2 in 0.189 s); isolated package install/load/uninstall passes.
Fixed the mutation test to change only the output block, and corrected Delaunay field documentation.
The full project gate is running with CPU limits.
Enhanced package checks pass (1/1 in 1.067 s): archive licenses, INDEX coverage, source-tree rejection and uninstall.
Corrected documented error fields against the gateway and fixed one miss_hit line-length issue; style is clean.
The gate passed Rust tests, no_std checks, generated-header checks and C smoke/example tests; Go checks are running.
The gate stopped at staticcheck because its default home cache is read-only.
Rerunning the unchanged gate with XDG_CACHE_HOME and the golangci-lint cache in a temporary writable directory.
The cache override resolved staticcheck; Go lint reports zero issues and race tests pass.
The gate is continuing through cross-platform builds; no source changes are needed.
WebAssembly replay passed all 11,281 rows with equal bits; Python binding tests passed all 11,305 cases.
The gate is checking Perl before the MATLAB and Excel steps.
The gate passed all MATLAB tests: docs 2/2, errors 5/5, part1 4/4, package 1/1 and replay 2/2.
Octave replay checked 11,281 rows with zero bit or status differences; Excel tests also passed.
Final gate result: exit 1 in the unrelated XLL clang-tidy step, after every MATLAB and Excel check passed.
misc-include-cleaner reports size_t in excel-xll/src/xll.c:10 and excel-xll/tests/harness.c:35 despite the existing stddef.h include.
Those files are outside the authorized paths. No lint configuration or protected source was changed.
All requested files are implemented; full GATE GREEN remains blocked by the XLL lint failure.
