Audit binding replay coverage and public documentation for D5, D6, and D7.
Read repository rules and existing verification evidence before changing the report.
Limit substantive changes to the report and verification tests; run focused checks and the declared gate.
Spec check passes (18 specs, 49 functions); inspected the test-only Kepler panic and started the full gate. Added audit regression tests before report changes.
The new audit tests fail as intended against the old report. C replay covers 28 functions; Python/wasm cover 55 through core-generated transport rows. Reading remaining bindings and documentation gaps before updating evidence.
