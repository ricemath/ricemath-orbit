# ORBIT-SVERIF-FIX-R3-4 worker notes
Plan: add XLL replay error-path witnesses (NoConvergence/NullPointer/Panic/UnknownError) in excel-xll/tests,
add f32 lambert_multi branch spot checks in capi/tests/smoke.c, update D5 table of docs/sverif/report.md.
Tests only; keep tools/gate.sh GREEN.
- added lambert_multi_branches_both_precisions to capi/tests/replay.rs; next smoke.c + XLL witnesses
- smoke.c lambert_multi_branches passes (310 checks); next XLL error witnesses in harness.c
- 2026-12-07T08:25:57Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/smoke.c, docs/worker-notes/demand-0faabc4bfbba4c87919b9f123968d945.md, excel-xll/tests/harness.c.
- XLL error_witnesses pass under wine (55 reg, 0 failures); next report.md D5/F2 rows
- report.md updated; sverif 29 pass; running full gate
- gate failed on clippy too_many_lines; split test via macro helper; rerunning gate
