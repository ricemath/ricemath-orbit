Review repair: verify five uncertainty wrappers missing from the bibliography register.
Read repository rules and existing writer parts; retain all implemented behavior.
Update only the appropriate documentation parts and run focused gate checks.
Reproduced the bibliography check: exactly five missing vector-wrapper entries; added same-as links in a dedicated writer part.
Bibliography links resolved all missing entries; regenerated the five rustdoc References sections with bibliography.py --write. Bibliography check and all 15 checker cases pass; focused Rust tests are running.
Parts, generated uncertainty forms, complete number-form index, lint rules/self-test and rustfmt pass. mw-test selection incorrectly supplied a pytest option to Cargo; rerunning explicit files with --full.
