# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 in `tools/lint/`).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, the structs
  `State`, `Classical`, `Equinoctial`, `Lambert`, `Hohmann`, `BiElliptic`, `J2Rates` and the enum
  `Direction`, and the vector helpers of `vector`.
- The anomaly conversions of `anomaly` and the Stumpff functions `stumpff_c2` and `stumpff_c3`, with unit
  tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 20 functions; fixtures for all of them with an mpmath oracle, an
  independent mpmath route and numpy or scipy values; fixture and spec checks in the gate.
