I will read the repository rules and the complete gate before changing setup.
I will compare gate requirements with the pinned setup and add regression checks.
I will keep the gate steps intact and run focused checks, then the project gate.
The setup omits maturin and Python venv support. Existing tests check gate preflight but do not verify setup coverage. I will add a setup recorder test and exact JavaScript pins.
The new regression test failed on the original setup with “setup must install maturin”. Setup now adds maturin 1.16.0 and Python dev/pip/venv packages. JavaScript packages and Node have exact version pins. I am checking all setup coverage and removed-provider failures.
All 87 Node prerequisite tests pass in about six seconds. Shell syntax and JavaScript syntax checks pass. The full offline gate is running; its prerequisite, metadata, fixture and spec checks have passed.
The gate passed C lint and reached Rust tests. A concurrent repeat of the Node suite hit the existing 3-second XLL link timeout under build load; I will rerun that check after the gate to avoid contention. The setup recorder now preserves the script path.
Pinned tools: Rust/clippy/rustfmt 1.100.1; Node 22.22.1; Go 1.26.11; maturin 1.16.0; ruff 0.17.6; pytest 9.2.0; miss_hit 0.9.44; TypeScript 5.9.3; eslint 9.39.5; prettier 3.10.1; typescript-eslint 8.74.0; @types/node 22.20.7; gofumpt 0.8.0; goimports 0.31.0; staticcheck 0.8.2; golangci-lint 2.15.0. Ubuntu packages provide the C, Perl, Octave and Wine tools.
Shell syntax checks pass. As expected, bash cannot parse the JavaScript prerequisite test; node --check passes for that file.
Ubuntu package installs now use archive snapshot 20261214T000000Z for fixed distribution package revisions. The setup coverage checks require the same snapshot for update and install. All setup tests pass. Network provisioning is not run in this offline session.
The full gate completed the Rust test compilation and is passing the test binaries. The setup changes retain every gate step and every existing action commit pin. I will finish with a quiet rerun of prerequisite tests after the full gate.
All 18 focused setup tests pass, including missing and inconsistent Ubuntu snapshots. Rust workspace tests and the validation report passed; the gate is building the no_std tests. No gate or library source change is needed.
The gate passed no_std tests, Rust documentation, the microcontroller builds, C smoke tests and C examples. It has reached the Go checks. The full runner installation remains untested because this session is offline.
The gate stopped at staticcheck because its default cache is read-only in this sandbox. I will rerun with XDG_CACHE_HOME under target/. This is a test environment change only; no gate check is skipped or changed.
