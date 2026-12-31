Task: repair the reported author post-check findings within the verification work.
Read PLAN.md and AGENTS.md, then inspect the verification documents and the named generator.
Keep generated data reproducible; run the focused typing, lint, and generator checks.
Do not run the whole gate; the factory owns that check.
Reproduced both Pyright errors before editing; changed the four loop iterables to tuples and made nstr output explicitly textual. Next: repeat lint and check generated-byte stability and Rust replay.
