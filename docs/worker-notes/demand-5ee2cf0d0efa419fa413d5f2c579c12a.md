Task: repair the reported author post-check findings within the verification work.
Read PLAN.md and AGENTS.md, then inspect the verification documents and the named generator.
Keep generated data reproducible; run the focused typing, lint, and generator checks.
Do not run the whole gate; the factory owns that check.
Reproduced both Pyright errors before editing; changed the four loop iterables to tuples and made nstr output explicitly textual. Next: repeat lint and check generated-byte stability and Rust replay.
Both Pyright errors and all four Refurb findings reproduced before repair. Focused lint, byte-identical regeneration and mw-test tests/sverif.rs are running; updated the repair ledger and existing changelog part.
Pyright now reports zero errors; Refurb exits zero and Ruff passes. mw-test cannot select Rust tests and invokes unsupported cargo --collect-only; using the focused cargo test target directly. Reference regeneration is still running.
Regenerated all 40 Lagrange references byte-identically (SHA256 92c45397f35ef5ad5e3083a975741c05c792a9f4038aaffe7a996360f834cadb). Pyright, Refurb, Ruff, lint-standard checker and diff whitespace check pass; focused Rust verification is finishing.
Finished: cargo test --offline --locked -j 2 --test sverif passes 64 tests, zero failures or ignores in 14.16 seconds. All six post-check diagnostics repaired; generated references unchanged. Whole gate deliberately deferred to factory as required.
