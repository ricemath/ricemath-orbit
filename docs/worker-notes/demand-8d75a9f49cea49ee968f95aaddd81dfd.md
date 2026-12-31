I will resolve the retained package-test failure in `tests/number_forms.rs`.
The file declares a local `tool_present` module, while the repository helper lives under `tests/tool_present/`.
I will use the shared helper, run the focused number forms integration test, and check the related generator step.
I inspected the package test failure and confirmed the existing shared helper path and API.
I changed `tests/number_forms.rs` to import `tests/tool_present/mod.rs` by explicit path.
The focused test passed: 2 passed; generator completeness check passed for 17 modules.
Rust formatting, clippy, lint standard v1, and Ruff checks passed; full gate omitted per session budget.
Final: review finding fixed; only focused checks ran because full gate exceeds session budget.
