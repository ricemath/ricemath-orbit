# Notes ORBIT-R-PACKAGE-IN-R-DIRECTORY
- Plan: r/ package; C wrappers and R wrappers and man pages generated from capi header by r/data-raw/gen_wrappers.py; static link to libricemath_orbit_capi.a.
- Tests: testthat replay of the native results TSV (like perl/t/10-replay.t), plus error tests. Gate step added; check_pages.py and under-construction.md updated.
- 2026-12-17T05:28:42Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-6edb8aeb962b433f95ac1ec0e80022a8.md.
- Done: generator, glue.c, tests, gate step, README, check_pages. R cannot run here (approval denied), so testthat was never run; C glue passes gcc -fsyntax-only, check_pages green.
