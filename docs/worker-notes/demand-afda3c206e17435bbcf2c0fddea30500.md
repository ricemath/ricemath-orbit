I will read the repository rules and the complete gate before changing setup.
I will compare gate requirements with the pinned setup and add regression checks.
I will keep the gate steps intact and run focused checks, then the project gate.
The setup omits maturin and Python venv support. Existing tests check gate preflight but do not verify setup coverage. I will add a setup recorder test and exact JavaScript pins.
The new regression test failed on the original setup with “setup must install maturin”. Setup now adds maturin 1.16.0 and Python dev/pip/venv packages. JavaScript packages and Node have exact version pins. I am checking all setup coverage and removed-provider failures.
All 87 Node prerequisite tests pass in about six seconds. Shell syntax and JavaScript syntax checks pass. The full offline gate is running; its prerequisite, metadata, fixture and spec checks have passed.
The gate passed C lint and reached Rust tests. A concurrent repeat of the Node suite hit the existing 3-second XLL link timeout under build load; I will rerun that check after the gate to avoid contention. The setup recorder now preserves the script path.
