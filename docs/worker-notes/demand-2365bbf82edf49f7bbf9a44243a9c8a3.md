Start: inspect state of csharp/ uncertain overloads, then continue.
Surveyed C ABI: 42 _propagate fns. Plan: Uncertain.cs (Measured, UncertainResult, Propagate helper) + overloads via generic native call; tests in csharp/tests; README; guide.
Writing tools/gen_csharp_uncertain.py (parses Java pilot table) -> csharp/src/Orbit.Uncertain.cs; then Uncertain.cs support, tests, README, guide.
C# tests pass (bash csharp/test.sh). Next README + guide + CHANGELOG.
- 2026-12-25T12:25:04Z launcher: no commit for 61 s; 409 s elapsed. Files changed so far: CHANGELOG.md, ada/src/ricemath_orbit-measured_extra.adb, ada/src/ricemath_orbit-measured_extra.ads, ada/src/ricemath_orbit-measured_orbit.adb, ada/src/ricemath_orbit-uncertain.ads, ada/tests/ricemath_orbit_uncertain_tests.adb, csharp/src/Orbit.Uncertain.cs, csharp/src/Support.cs, csharp/src/Uncertain.cs, csharp/tests/Program.cs, csharp/tests/UncertainCheck.cs, docs/ada.md.
README, guide, changelog done; running check_pages and gate.
