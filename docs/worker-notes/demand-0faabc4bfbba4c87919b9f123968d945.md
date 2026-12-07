# ORBIT-SVERIF-FIX-R3-4 worker notes
Plan: add XLL replay error-path witnesses (NoConvergence/NullPointer/Panic/UnknownError) in excel-xll/tests,
add f32 lambert_multi branch spot checks in capi/tests/smoke.c, update D5 table of docs/sverif/report.md.
Tests only; keep tools/gate.sh GREEN.
- added lambert_multi_branches_both_precisions to capi/tests/replay.rs; next smoke.c + XLL witnesses
- smoke.c lambert_multi_branches passes (310 checks); next XLL error witnesses in harness.c
