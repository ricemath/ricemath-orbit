Review repair: verify five uncertainty wrappers missing from the bibliography register.
Read repository rules and existing writer parts; retain all implemented behavior.
Update only the appropriate documentation parts and run focused gate checks.
Reproduced the bibliography check: exactly five missing vector-wrapper entries; added same-as links in a dedicated writer part.
Bibliography links resolved all missing entries; regenerated the five rustdoc References sections with bibliography.py --write. Bibliography check and all 15 checker cases pass; focused Rust tests are running.
Parts, generated uncertainty forms, complete number-form index, lint rules/self-test and rustfmt pass. mw-test selection incorrectly supplied a pytest option to Cargo; rerunning explicit files with --full.
Focused mw-test run passed: bibliography 2/2, generated Monte Carlo 12/12, vector propagation 3/3 (17 total). Checking Clippy and generated documentation before final handoff.
Final: five same-as bibliography entries and generated References sections are complete; all 17 focused Rust tests, 15 bibliography cases, generator/index checks, lint self-tests, rustfmt and library Clippy passed. Full gate intentionally left to factory per packet.
Documentation build exposed five unresolved generated reference links. Imported the existing plain function names and kept the same calls so generated links resolve without changing the bibliography generator.
Resolved generated reference links by importing plain functions and simplifying existing rustdoc links; no numerical changes. Final focused checks complete; full gate remains a factory check.
Final strict rustdoc build passed with warnings denied; bibliography check remains green. Ready for factory gate.
