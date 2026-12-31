I inspected PLAN.md and the named platform tests, then checked the release workflow and C API test steps.
The workflow archive-copy correction and native/musl C library build ordering were already present on the task base.
I updated soname discovery to check target-triple output before normal target output and release/, with a one-line skip for musl/cross targets and an error on ordinary Linux; I fixed the Clippy findings without lint exceptions.
I updated uncertain_header to honor CARGO_TARGET_DIR and create the target folder. release_workflows.rs already had its whole-file Unix cfg, so Windows cannot compile its Unix shell/mode test code.
Focused C API tests passed: soname (2) and uncertain_header (4). C API all-target Clippy and cargo fmt --check passed.
release_workflows passed 3 checks but failed the existing CPAN tag test: its generated shell script reported an empty archive version. This is outside the requested platform fixes.
I did not run tools/gate.sh because the packet explicitly prohibits the whole gate in this session. Work is complete; factory gate remains to run.
