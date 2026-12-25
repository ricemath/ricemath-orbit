Start: inspect state of csharp/ uncertain overloads, then continue.
Surveyed C ABI: 42 _propagate fns. Plan: Uncertain.cs (Measured, UncertainResult, Propagate helper) + overloads via generic native call; tests in csharp/tests; README; guide.
Writing tools/gen_csharp_uncertain.py (parses Java pilot table) -> csharp/src/Orbit.Uncertain.cs; then Uncertain.cs support, tests, README, guide.
C# tests pass (bash csharp/test.sh). Next README + guide + CHANGELOG.
